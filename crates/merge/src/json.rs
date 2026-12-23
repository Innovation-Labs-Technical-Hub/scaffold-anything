//! JSON has no comments; key order is kept.

use serde_json::{Map, Value};

use crate::owners::{Owners, child};
use crate::{Fragment, MergeError, invalid};

pub(crate) fn merge(fragments: &[Fragment<'_>]) -> Result<String, MergeError> {
    let mut owners = Owners::default();
    let mut result = Value::Object(Map::new());
    for fragment in fragments {
        let value: Value =
            serde_json::from_str(fragment.text).map_err(|e| invalid(fragment.module, e))?;
        if !value.is_object() {
            return Err(invalid(fragment.module, "the top level is not an object"));
        }
        into(&mut result, value, "", fragment.module, &mut owners)?;
    }
    // The alternate form is indented and cannot fail, unlike the serializer.
    Ok(format!("{result:#}\n"))
}

fn into(
    target: &mut Value,
    incoming: Value,
    key: &str,
    module: &str,
    owners: &mut Owners,
) -> Result<(), MergeError> {
    match (target, incoming) {
        (Value::Object(target), Value::Object(incoming)) => {
            for (name, value) in incoming {
                let key = child(key, &name);
                if let Some(existing) = target.get_mut(&name) {
                    into(existing, value, &key, module, owners)?;
                } else {
                    record(&value, &key, module, owners);
                    target.insert(name, value);
                }
            }
            Ok(())
        }
        (Value::Array(target), Value::Array(incoming)) => {
            for value in incoming {
                if !target.contains(&value) {
                    target.push(value);
                }
            }
            Ok(())
        }
        (target, incoming) if *target == incoming => Ok(()),
        _ => Err(owners.conflict(key, module)),
    }
}

fn record(value: &Value, key: &str, module: &str, owners: &mut Owners) {
    owners.record(key, module);
    if let Value::Object(map) = value {
        for (name, value) in map {
            record(value, &child(key, name), module, owners);
        }
    }
}
