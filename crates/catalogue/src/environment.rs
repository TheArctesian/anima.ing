/// The example environment file `example`, with each variable of `generated` set to the value
/// that `value` gives for its name. A generated variable that the example does not name is added
/// at the end.
#[must_use]
pub fn environment_file(
    example: &str,
    generated: &[String],
    mut value: impl FnMut(&str) -> String,
) -> String {
    let mut written: Vec<&str> = Vec::new();
    let mut file: Vec<String> = example
        .lines()
        .map(|line| match generated_name(line, generated) {
            Some(name) => {
                written.push(name);
                format!("{name}={}", value(name))
            }
            None => line.to_owned(),
        })
        .collect();
    for name in generated {
        if !written.contains(&name.as_str()) {
            file.push(format!("{name}={}", value(name)));
        }
    }
    let mut text = file.join("\n");
    text.push('\n');
    text
}

/// The name of the variable that `line` sets, when it is one of `generated`.
fn generated_name<'a>(line: &str, generated: &'a [String]) -> Option<&'a str> {
    if line.trim_start().starts_with('#') {
        return None;
    }
    let (name, _) = line.split_once('=')?;
    generated
        .iter()
        .find(|own| own.as_str() == name.trim())
        .map(String::as_str)
}
