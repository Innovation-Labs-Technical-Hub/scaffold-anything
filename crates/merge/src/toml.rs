//! TOML keeps comments, blank lines and key order.

use toml_edit::{DocumentMut, Item, Table, Value};

use crate::owners::{Owners, child};
use crate::{Fragment, MergeError, invalid};

/// Tables are printed by their position in the document. Each fragment's
/// tables are moved past everything that came before it.
const POSITIONS_PER_FRAGMENT: isize = 100_000;

pub(crate) fn merge(fragments: &[Fragment<'_>]) -> Result<String, MergeError> {
    let mut owners = Owners::default();
    let mut result = DocumentMut::new();
    let mut offset = 0;
    for (index, fragment) in fragments.iter().enumerate() {
        let incoming: DocumentMut = fragment
            .text
            .parse()
            .map_err(|e| invalid(fragment.module, e))?;
        if index == 0 {
            record(incoming.as_item(), "", fragment.module, &mut owners);
            result = incoming;
            continue;
        }
        offset += POSITIONS_PER_FRAGMENT;
        let mut incoming = incoming.as_table().clone();
        shift_positions(&mut incoming, offset);
        table_into(
            result.as_table_mut(),
            incoming,
            "",
            fragment.module,
            &mut owners,
        )?;
    }
    Ok(result.to_string())
}

fn shift_positions(table: &mut Table, offset: isize) {
    if let Some(position) = table.position() {
        table.set_position(Some(position + offset));
    }
    for (_, item) in table.iter_mut() {
        if let Item::Table(child) = item {
            shift_positions(child, offset);
        }
    }
}

fn table_into(
    target: &mut Table,
    incoming: Table,
    key: &str,
    module: &str,
    owners: &mut Owners,
) -> Result<(), MergeError> {
    for (name, item) in incoming {
        let key = child(key, &name);
        match (target.get_mut(&name), item) {
            (None, item) => {
                record(&item, &key, module, owners);
                target.insert(&name, item);
            }
            (Some(Item::Table(existing)), Item::Table(table)) => {
                table_into(existing, table, &key, module, owners)?;
            }
            (Some(Item::Value(Value::Array(existing))), Item::Value(Value::Array(added))) => {
                array_into(existing, added);
            }
            (Some(Item::Value(existing)), Item::Value(value))
                if existing.to_string().trim() == value.to_string().trim() => {}
            _ => return Err(owners.conflict(&key, module)),
        }
    }
    Ok(())
}

fn array_into(target: &mut toml_edit::Array, added: toml_edit::Array) {
    let mut appended = false;
    for value in added {
        let text = value.to_string();
        if !target.iter().any(|v| v.to_string().trim() == text.trim()) {
            target.push_formatted(value);
            appended = true;
        }
    }
    // Appended values bring their own spacing; an untouched array keeps its.
    if appended {
        target.fmt();
    }
}

fn record(item: &Item, key: &str, module: &str, owners: &mut Owners) {
    owners.record(key, module);
    if let Some(table) = item.as_table_like() {
        for (name, item) in table.iter() {
            record(item, &child(key, name), module, owners);
        }
    }
}
