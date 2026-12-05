use std::collections::HashMap;

use crate::{Headers, OperationInput};

#[allow(clippy::type_complexity)]
pub fn modify_request(
    input: &mut OperationInput,
    headers: Headers,
    parameters: HashMap<String, String>,
    modifiers: Vec<fn(&mut OperationInput) -> Result<(), Box<dyn std::error::Error + Send + Sync>>>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    for (k, v) in headers.iter() {
        input.headers.insert(k, v);
    }
    parameters.iter().for_each(|(k, v)| {
        input.parameters.insert(k.clone(), v.clone());
    });

    for modifier in modifiers {
        modifier(input)?;
    }

    Ok(())
}
