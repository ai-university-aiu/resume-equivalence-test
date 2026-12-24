// Import the error types - Purpose: Say what went wrong
use crate::error_model::{Outcome, ResumeError};
// Import the reading traits - Purpose: Build a value while watching the keys
use serde::de::{Deserialize, Deserializer, Error, MapAccess, SeqAccess, Visitor};
// Import the value types - Purpose: The result of reading
use serde_json::{Map, Number, Value};

// Name the start of the refusal message - Purpose: Tell a repeated key from a malformed document
const STRICT_JSON_REPEATED: &str = "repeated key ";

// Define a wrapper around a value - Purpose: Attach the strict reading rules to it
struct StrictValue(Value);

// Implement reading for the wrapper - Purpose: Let the parser drive the visitor
impl<'de> Deserialize<'de> for StrictValue {
    // Define the reading function - Purpose: Accept whatever item comes next
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Visit the item - Purpose: The visitor builds the value
        deserializer.deserialize_any(StrictVisitor).map(StrictValue)
    }
}

// Define the visitor - Purpose: Build each kind of item
struct StrictVisitor;

// Implement the visitor - Purpose: Refuse an object that repeats a key
impl<'de> Visitor<'de> for StrictVisitor {
    // Name the produced type - Purpose: An ordinary JSON value
    type Value = Value;

    // Describe what is expected - Purpose: Required for error messages
    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        // Write the description - Purpose: Any item is acceptable
        formatter.write_str("any JSON value")
    }

    // Build a boolean - Purpose: Keep the value
    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        // Return it - Purpose: No keys to check
        Ok(Value::Bool(value))
    }

    // Build a signed whole number - Purpose: Keep the value
    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        // Return it - Purpose: No keys to check
        Ok(Value::Number(value.into()))
    }

    // Build an unsigned whole number - Purpose: Keep the value
    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        // Return it - Purpose: No keys to check
        Ok(Value::Number(value.into()))
    }

    // Build a fractional number - Purpose: Keep the value
    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        // Return it - Purpose: A number that is not finite becomes null
        Ok(Number::from_f64(value).map_or(Value::Null, Value::Number))
    }

    // Build a text - Purpose: Keep the value
    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        // Return it - Purpose: No keys to check
        Ok(Value::String(value.to_string()))
    }

    // Build a null - Purpose: Keep the value
    fn visit_unit<E>(self) -> Result<Value, E> {
        // Return it - Purpose: No keys to check
        Ok(Value::Null)
    }

    // Build a list - Purpose: Check every item inside
    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<Value, A::Error> {
        // Start an empty list - Purpose: Items are added one by one
        let mut items = Vec::new();
        // Read every item - Purpose: Each is checked strictly
        while let Some(StrictValue(item)) = sequence.next_element()? {
            // Keep the item - Purpose: Preserve order
            items.push(item);
        }
        // Return the list - Purpose: All items passed
        Ok(Value::Array(items))
    }

    // Build an object - Purpose: This is where keys can repeat
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        // Start an empty object - Purpose: Pairs are added one by one
        let mut object = Map::new();
        // Read every pair - Purpose: Watch each key
        while let Some(key) = access.next_key::<String>()? {
            // Read the value - Purpose: Check it strictly too
            let StrictValue(value) = access.next_value()?;
            // Add the pair and refuse a repeat - Purpose: A repeated key hides one of two meanings
            if object.insert(key.clone(), value).is_some() {
                // Report the repeat - Purpose: Name the key
                return Err(A::Error::custom(format!("{STRICT_JSON_REPEATED}\"{key}\"")));
            }
        }
        // Return the object - Purpose: All keys were distinct
        Ok(Value::Object(object))
    }
}

// Define a function that parses a document strictly - Purpose: Every JSON input goes through here
pub fn strict_json_parse(bytes: &[u8], name: &str) -> Outcome<Value> {
    // Parse with the strict rules - Purpose: Depth is limited by the parser
    serde_json::from_slice::<StrictValue>(bytes).map(|strict| strict.0).map_err(|error| {
        // Read the message - Purpose: Choose the kind of failure
        let message = format!("{name}: {error}");
        // Choose the kind - Purpose: A repeated key is a schema error and anything else is unreadable
        if message.contains(STRICT_JSON_REPEATED) { ResumeError::Configuration(message) } else { ResumeError::Unreadable(message) }
    })
}

// Define a function that reads a typed document - Purpose: Rules, policies, and listings have fixed shapes
pub fn strict_json_parse_as<T: serde::de::DeserializeOwned>(bytes: &[u8], name: &str) -> Outcome<T> {
    // Parse strictly first - Purpose: Refuse repeated keys
    let value = strict_json_parse(bytes, name)?;
    // Convert to the shape - Purpose: A wrong shape is a schema error
    serde_json::from_value(value).map_err(|error| ResumeError::Configuration(format!("{name}: {error}")))
}
