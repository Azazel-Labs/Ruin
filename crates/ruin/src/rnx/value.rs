//! Rune's values as what a page has: texts, attributes and component data, and how they're named in a message.

use ruin::bind::Data;
use rune::Value;
use rune::runtime::Object;

pub(super) fn value<T: rune::ToValue>(of: T) -> Value {
    // Only a lack of memory keeps a plain value from being one of Rune's.
    rune::to_value(of).expect("there's memory for a value")
}

pub(super) fn component_value(data: Data) -> Value {
    match data {
        Data::Null => rune::to_value(()),
        Data::Bool(b) => rune::to_value(b),
        Data::Num(n) if n.fract() == 0.0 && n.abs() <= 9007199254740991.0 => rune::to_value(n as i64),
        Data::Num(n) => rune::to_value(n),
        Data::Str(s) => rune::to_value(s),
        Data::List(items) => rune::to_value(items.into_iter().map(component_value).collect::<Vec<_>>()),
        Data::Map(fields) => {
            let mut obj = Object::new();
            for (name, value) in fields {
                obj.insert(name.as_str().try_into().expect("a field name"), component_value(value))
                    .expect("a record field");
            }
            rune::to_value(obj)
        }
    }
    .expect("a component value")
}

// This conversion runs outside the VM's instruction counter. Limit the walk
// even for a cyclic object or many references to the same list.
pub(super) fn component_data(value: &Value, depth: usize, left: &mut usize) -> Option<Data> {
    if depth >= 64 || *left == 0 {
        return None;
    }
    *left -= 1;
    if let Ok(text) = value.borrow_string_ref() {
        return Some(text.to_owned().into());
    }
    if let Ok(n) = value.as_integer::<i64>() {
        return Some((n as f64).into());
    }
    if let Ok(n) = rune::from_value::<f64>(value.clone()) {
        return Some(n.into());
    }
    if let Ok(b) = rune::from_value::<bool>(value.clone()) {
        return Some(b.into());
    }
    if value.into_unit().is_ok() {
        return Some(Data::Null);
    }
    if let Ok(option) = value.borrow_ref::<Option<Value>>() {
        return match &*option {
            Some(v) => component_data(v, depth + 1, left),
            None => Some(Data::Null),
        };
    }
    if let Ok(object) = value.borrow_ref::<Object>() {
        let mut fields = vec![];
        for (key, v) in object.iter() {
            fields.push((key.as_str().to_owned(), component_data(v, depth + 1, left)?));
        }
        return Some(Data::Map(fields));
    }
    if let Ok(list) = value.borrow_ref::<rune::runtime::Vec>() {
        let values = list
            .iter()
            .map(|v| component_data(v, depth + 1, left))
            .collect::<Option<Vec<_>>>()?;
        return Some(Data::List(values));
    }
    text_of(value).map(Data::from)
}

/// An attribute's value. `()`, `false` and `None` leave the attribute out, `true` is one without a value, and a list is
/// what's in it with spaces between, for `class={["boat", if out { "out" }]}`. In a `class` an object is the names in it
/// whose values hold, and in a `style` it's declarations.
pub(super) fn attr_of(name: &str, value: &Value) -> Result<Option<String>, Value> {
    if let Some(text) = text_of(value) {
        return Ok(Some(text));
    }
    if value.into_unit().is_ok() {
        return Ok(None);
    }
    if let Ok(on) = rune::from_value::<bool>(value.clone()) {
        return Ok(on.then(String::new));
    }
    if let Ok(option) = value.borrow_ref::<Option<Value>>() {
        return match &*option {
            Some(v) => attr_of(name, v),
            None => Ok(None),
        };
    }
    if let Ok(list) = rune::from_value::<Vec<Value>>(value.clone()) {
        let mut words = vec![];
        for v in &list {
            words.extend(attr_of(name, v)?);
        }
        return Ok(Some(words.join(if name == "style" { "; " } else { " " })));
    }
    if let ("class" | "style", Ok(object)) = (name, value.borrow_ref::<Object>()) {
        // An object has no order of its own, and the page shouldn't differ from one build to the next.
        let mut fields: Vec<_> = object.iter().map(|(k, v)| (k.as_str(), v)).collect();
        fields.sort_by_key(|(k, _)| *k);
        let mut words = vec![];
        for (key, v) in fields {
            let Some(said) = attr_of("", v)? else { continue };
            if name == "class" {
                words.push(key.to_owned());
            } else if !said.is_empty() {
                let custom = key.starts_with("--");
                let property = if custom { key.to_owned() } else { key.replace('_', "-") };
                words.push(format!("{property}: {said}"));
            }
        }
        return Ok(Some(words.join(if name == "class" { " " } else { "; " })));
    }
    Err(value.clone())
}

/// A text or a number as text.
pub(super) fn text_of(value: &Value) -> Option<String> {
    if let Ok(text) = value.borrow_string_ref() {
        return Some(text.to_owned());
    }
    if let Ok(n) = value.as_integer::<i64>() {
        return Some(n.to_string());
    }
    if let Ok(n) = rune::from_value::<f64>(value.clone()) {
        return Some(n.to_string());
    }
    rune::from_value::<char>(value.clone()).ok().map(String::from)
}

/// `a Boat` or `an Object`, for a message.
pub(super) fn type_name(value: &Value) -> String {
    with_article(&value.type_info().to_string())
}

/// The type at `path`, as [`type_name`] has it.
pub(super) fn with_article(path: &str) -> String {
    let name = path.rsplit("::").next().unwrap_or(path);
    let article = if name.starts_with(['A', 'E', 'I', 'O', 'i']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {name}")
}
