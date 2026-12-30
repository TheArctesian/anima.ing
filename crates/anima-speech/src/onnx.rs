//! What an ONNX file asks for beyond itself: a file beside it, or an operator that the library does not have. The check
//! walks the protobuf fields of `onnx.proto3` and skips the weights, so it keeps none of the file in memory.

use std::io::{BufReader, Read, Seek, SeekFrom};

/// The operator sets that ONNX Runtime has inside.
const OPERATOR_SETS: [&str; 8] = [
    "",
    "ai.onnx",
    "ai.onnx.ml",
    "ai.onnx.training",
    "ai.onnx.preview.training",
    "com.microsoft",
    "com.microsoft.nchwc",
    "com.microsoft.dml",
];
/// More levels of a graph in a graph than a real model has.
const MAX_DEPTH: u8 = 32;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("the file does not read as an ONNX model")]
    Unreadable,
    #[error("the model keeps weights in a different file")]
    ExternalFile,
    #[error("the model needs an operator that is not built in")]
    Operator,
}

impl From<std::io::Error> for Refused {
    fn from(_: std::io::Error) -> Self {
        Self::Unreadable
    }
}

/// The messages of `onnx.proto3` that can hold what the check looks for.
#[derive(Clone, Copy)]
enum Message {
    Model,
    OperatorSet,
    Graph,
    Node,
    Attribute,
    Tensor,
    SparseTensor,
}

enum Field {
    Inside(Message),
    /// The name of an operator set.
    Domain,
    External,
    /// A function brings operators of its own.
    Function,
    /// `data_location`: 1 is a different file.
    Location,
    Other,
}

const fn field(message: Message, number: u64) -> Field {
    match (message, number) {
        (Message::Model, 7) | (Message::Attribute, 6 | 11) => Field::Inside(Message::Graph),
        (Message::Model, 8) => Field::Inside(Message::OperatorSet),
        (Message::Model, 25) => Field::Function,
        (Message::Graph, 1) => Field::Inside(Message::Node),
        (Message::Graph, 5) | (Message::Attribute, 5 | 10) | (Message::SparseTensor, 1 | 2) => {
            Field::Inside(Message::Tensor)
        }
        (Message::Graph, 15) | (Message::Attribute, 22 | 23) => {
            Field::Inside(Message::SparseTensor)
        }
        (Message::Node, 5) => Field::Inside(Message::Attribute),
        (Message::OperatorSet, 1) | (Message::Node, 7) => Field::Domain,
        (Message::Tensor, 13) => Field::External,
        (Message::Tensor, 14) => Field::Location,
        _ => Field::Other,
    }
}

struct Walk<R> {
    file: BufReader<R>,
    at: u64,
}

impl<R: Read + Seek> Walk<R> {
    fn number(&mut self) -> Result<u64, Refused> {
        let mut value = 0u64;
        for shift in (0..64).step_by(7) {
            let mut byte = [0u8];
            self.file.read_exact(&mut byte)?;
            self.at += 1;
            value |= u64::from(byte[0] & 0x7f) << shift;
            if byte[0] & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(Refused::Unreadable)
    }

    fn skip(&mut self, bytes: u64) -> Result<(), Refused> {
        let step = i64::try_from(bytes).map_err(|_| Refused::Unreadable)?;
        self.file.seek_relative(step)?;
        self.at += bytes;
        Ok(())
    }

    fn domain(&mut self, length: u64) -> Result<(), Refused> {
        if length > 64 {
            return Err(Refused::Operator);
        }
        let mut name = String::new();
        self.at += length;
        let read = (&mut self.file).take(length).read_to_string(&mut name)?;
        if read as u64 == length && OPERATOR_SETS.contains(&name.as_str()) {
            Ok(())
        } else {
            Err(Refused::Operator)
        }
    }

    fn message(&mut self, message: Message, end: u64, depth: u8) -> Result<(), Refused> {
        if depth > MAX_DEPTH {
            return Err(Refused::Unreadable);
        }
        while self.at < end {
            let tag = self.number()?;
            let field = field(message, tag >> 3);
            match tag & 7 {
                0 => {
                    let value = self.number()?;
                    if matches!(field, Field::Location) && value != 0 {
                        return Err(Refused::ExternalFile);
                    }
                }
                1 => self.skip(8)?,
                5 => self.skip(4)?,
                2 => self.part(&field, end, depth)?,
                _ => return Err(Refused::Unreadable),
            }
        }
        if self.at == end {
            Ok(())
        } else {
            Err(Refused::Unreadable)
        }
    }

    fn part(&mut self, field: &Field, end: u64, depth: u8) -> Result<(), Refused> {
        let length = self.number()?;
        let last = self.at.checked_add(length).filter(|last| *last <= end);
        let last = last.ok_or(Refused::Unreadable)?;
        match field {
            Field::Inside(message) => self.message(*message, last, depth + 1),
            Field::Domain => self.domain(length),
            Field::External => Err(Refused::ExternalFile),
            Field::Function => Err(Refused::Operator),
            Field::Location | Field::Other => self.skip(length),
        }
    }
}

/// # Errors
/// [`Refused`] for a model that needs a different file or an operator of its own.
pub fn check(mut file: impl Read + Seek) -> Result<(), Refused> {
    let end = file.seek(SeekFrom::End(0))?;
    file.rewind()?;
    let mut walk = Walk {
        file: BufReader::new(file),
        at: 0,
    };
    walk.message(Message::Model, end, 0)
}

#[cfg(test)]
mod tests;
