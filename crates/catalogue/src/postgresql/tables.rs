//! H137. Compare table names only. The two text formats do not escape identifiers,
//! so accept a small, unambiguous subset and refuse the entire comparison on doubt.
use std::collections::{BTreeMap, BTreeSet};

/// The caller must establish successful completion and complete, lossless output
/// for the same restore check. Use `Unverified` if any of these facts is unknown.
#[derive(Clone, Copy)]
pub enum TableReport<'a> {
    Unverified,
    Verified(&'a str),
}

/// None of these outcomes proves the data or the restore is sound.
#[derive(Debug, PartialEq, Eq)]
pub enum TableComparison {
    Inconclusive,
    Missing(Vec<String>),
    SameNames,
}

/// Compare a verified `pg_restore --list` with the output of [`super::check_command`].
#[must_use]
pub fn compare_tables(list: TableReport<'_>, found: TableReport<'_>) -> TableComparison {
    let (TableReport::Verified(list), TableReport::Verified(found)) = (list, found) else {
        return TableComparison::Inconclusive;
    };
    let (Some(expected), Some(actual)) = (listed(list), restored(found)) else {
        return TableComparison::Inconclusive;
    };
    if actual == expected {
        TableComparison::SameNames
    } else if actual.is_subset(&expected) {
        TableComparison::Missing(expected.difference(&actual).cloned().collect())
    } else {
        TableComparison::Inconclusive
    }
}

fn name(text: &str) -> bool {
    matches!(
        text.as_bytes().first(),
        Some(b'a'..=b'z' | b'A'..=b'Z' | b'_')
    ) && text.len() <= 63
        && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn number(text: &str) -> Option<u32> {
    let value = text.parse::<u32>().ok()?;
    (value != 0 && value.to_string() == text).then_some(value)
}

fn restored(text: &str) -> Option<BTreeSet<String>> {
    let mut tables = BTreeSet::new();
    for line in text.strip_suffix('\n')?.split('\n') {
        let key = line.strip_prefix("t:")?;
        let (schema, table) = key.split_once('.')?;
        if !name(schema) || !name(table) || !tables.insert(key.to_owned()) {
            return None;
        }
    }
    Some(tables)
}

fn listed(text: &str) -> Option<BTreeSet<String>> {
    let mut entries = BTreeSet::new();
    let mut tables = BTreeMap::new();
    let mut constraints = BTreeSet::new();
    let mut constraint_ids = BTreeSet::new();
    let mut objects = BTreeMap::new();
    let mut data = BTreeSet::new();
    for line in text.strip_suffix('\n')?.split('\n') {
        if entries.is_empty() && line.starts_with(';') {
            continue;
        }
        let (id, rest) = line.split_once("; ")?;
        if !entries.insert(number(id)?) {
            return None;
        }
        // A schema named DATA is still a table in pg_class (1259).
        let fields: Vec<_> = rest.split(' ').take(8).collect();
        match fields.as_slice() {
            ["1259", oid, "TABLE", schema, table, owner] => {
                let key = qualified(schema, table, owner)?;
                if tables.insert(key, *owner).is_some()
                    || objects
                        .insert(number(oid)?, (*schema, *table, *owner))
                        .is_some()
                {
                    return None;
                }
            }
            ["0", oid, "TABLE", "DATA", schema, table, owner] => {
                let id = number(oid)?;
                if !data.insert(id) || objects.get(&id) != Some(&(*schema, *table, *owner)) {
                    return None;
                }
            }
            ["2606", oid, "CONSTRAINT", schema, table, constraint, owner] => {
                let key = qualified(schema, table, owner)?;
                if !name(constraint)
                    || tables.get(&key) != Some(owner)
                    || !constraint_ids.insert(number(oid)?)
                    || !constraints.insert((key, *constraint))
                {
                    return None;
                }
            }
            _ => return None,
        }
    }
    (!tables.is_empty()).then(|| tables.into_keys().collect())
}

fn qualified(schema: &str, table: &str, owner: &str) -> Option<String> {
    (name(schema) && name(table) && name(owner)).then(|| format!("{schema}.{table}"))
}

#[cfg(test)]
mod tests {
    use super::{
        TableComparison::{Inconclusive, Missing, SameNames},
        TableReport::{Unverified, Verified},
        compare_tables,
    };

    const TABLE: &str = "1; 1259 10 TABLE public x app\n";
    const FOUND: &str = "t:public.x\n";

    #[test]
    fn h137_a_missing_table_cannot_hide_behind_a_present_prefix() {
        for row in [
            "2; 1259 11 TABLE public x y app\n",
            "2; 1259 11 TABLE public x.y app\n",
            "2; 1259 11 TABLE public.x y app\n",
            "2; 1259 11 TABLE public  x app\n",
            "2; 1259 11 TABLE public x\ty app\n",
            "2; 1259 11 TABLE public x app\n",
            "2; 1259 10 TABLE public y app\n",
            "1; 1259 11 TABLE public y app\n",
            "2; 0 11 TABLE DATA public y app\n",
            "2; 0 10 TABLE DATA public x other\n",
            "2; 1259 11 TABLE public y\n",
            "2; 1259 11 TABLE public y app",
            "unexpected\n",
        ] {
            let list = format!("{TABLE}{row}");
            assert_eq!(
                compare_tables(Verified(&list), Verified(FOUND)),
                Inconclusive,
                "{row:?}"
            );
        }
    }

    #[test]
    fn h137_data_as_schema_is_distinct_from_a_data_entry() {
        let list = format!("{TABLE}2; 1259 11 TABLE DATA y app\n3; 0 11 TABLE DATA DATA y app\n");
        assert_eq!(
            compare_tables(Verified(&list), Verified(FOUND)),
            Missing(vec!["DATA.y".to_owned()])
        );
        assert_eq!(
            compare_tables(Verified(&list), Verified("t:DATA.y\nt:public.x\n")),
            SameNames
        );
    }

    #[test]
    fn h137_a_newline_in_one_name_cannot_make_two_matching_rows() {
        let sql = crate::postgresql::tables_query();
        assert!(sql.contains(
            "pg_catalog.octet_length(pg_catalog.translate(schemaname::text || tablename::text"
        ));
        assert!(sql.contains("THEN 't:' || schemaname || '.' || tablename ELSE '!' END"));
        let list = format!("{TABLE}2; 1259 11 TABLE public y app\n");
        for found in ["public.x\npublic.y\n", "!\n", "t:public.x\n!\n"] {
            assert_eq!(
                compare_tables(Verified(&list), Verified(found)),
                Inconclusive
            );
        }
    }

    #[test]
    fn h137_constraints_must_be_unique_and_belong_to_the_table() {
        let list = format!("{TABLE}2; 2606 12 CONSTRAINT public x x_pkey app\n");
        for row in [
            "3; 2606 13 CONSTRAINT public x other wrong_owner\n",
            "3; 2606 12 CONSTRAINT public x other app\n",
            "3; 2606 13 CONSTRAINT public x x_pkey app\n",
        ] {
            assert_eq!(
                compare_tables(Verified(&format!("{list}{row}")), Verified(FOUND)),
                Inconclusive
            );
        }
    }

    #[test]
    fn h137_empty_unverified_or_ambiguous_reports_are_inconclusive() {
        for list in [
            Unverified,
            Verified(""),
            Verified("; only comments\n"),
            Verified("invalid\n"),
        ] {
            assert_eq!(compare_tables(list, Verified(FOUND)), Inconclusive);
        }
        for result in [
            Unverified,
            Verified(""),
            Verified("t:public.x"),
            Verified("public.x\n"),
            Verified("!\n"),
            Verified("t:public.x \n"),
            Verified("t:public.x\nt:public.x\n"),
            Verified("t:public.x\nt:public.y\n"),
            Verified("t:public.x.y\n"),
        ] {
            assert_eq!(compare_tables(Verified(TABLE), result), Inconclusive);
        }
    }
}
