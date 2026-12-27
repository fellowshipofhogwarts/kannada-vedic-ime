//! wire.rs — the IBus text and panel-item formats on D-Bus.
//!
//! IBus sends its objects as D-Bus structures, and every nested object (and the
//! signal argument holding it) is a *variant*:
//!
//! ```text
//! IBusText      = (sa{sv}sv)          ("IBusText", {}, text, <IBusAttrList>)
//! IBusAttrList  = (sa{sv}av)          ("IBusAttrList", {}, [ <IBusAttribute>, … ])
//! IBusAttribute = (sa{sv}uuuu)        ("IBusAttribute", {}, type, value, start, end)
//! IBusProperty  = (sa{sv}suvsvbbuvv)  ("IBusProperty", {}, key, type, <label>, icon,
//!                                      <tooltip>, sensitive, visible, state,
//!                                      <sub-props>, <symbol>)
//! IBusPropList  = (sa{sv}av)          ("IBusPropList", {}, [ <IBusProperty>, … ])
//! ```
//!
//! The second field of each is the (always empty) attachments dictionary. A
//! structure field or array element of type `v` is a `Value::Value`; the signal
//! argument itself is the `Value::Structure` (a `Value` always travels as a
//! variant).
//!
//! IBusText is proven on a real IBus (stage A). IBusProperty / IBusPropList are
//! written from the IBus sources (ibusproperty.c) and are only used for the panel
//! menu: if they were wrong, typing would still work and only the menu would be
//! missing.

use std::collections::HashMap;

use zbus::zvariant::{Array, Dict, Str, StructureBuilder, Type, Value};

/// IBUS_ATTR_TYPE_UNDERLINE and IBUS_ATTR_UNDERLINE_SINGLE.
const ATTR_UNDERLINE: u32 = 1;
const UNDERLINE_SINGLE: u32 = 1;

/// IBUS_PROP_TYPE_TOGGLE.
const PROP_TYPE_TOGGLE: u32 = 1;
/// IBUS_PROP_STATE_UNCHECKED / IBUS_PROP_STATE_CHECKED.
const PROP_STATE_UNCHECKED: u32 = 0;
const PROP_STATE_CHECKED: u32 = 1;

fn string(s: &str) -> Value<'static> {
    Value::Str(Str::from(s.to_owned()))
}

fn empty_attachments() -> Value<'static> {
    Value::Dict(Dict::from(HashMap::<String, Value<'static>>::new()))
}

fn structure(fields: Vec<Value<'static>>) -> Value<'static> {
    let mut builder = StructureBuilder::new();
    for field in fields {
        builder = builder.append_field(field);
    }
    Value::Structure(builder.build().expect("a structure has at least one field"))
}

/// `IBusAttrList`, with one single-underline attribute over `chars` characters
/// when `underline` is set.
fn attr_list(chars: u32, underline: bool) -> Value<'static> {
    let mut attrs = Array::new(<Value<'static> as Type>::SIGNATURE); // av
    if underline && chars > 0 {
        let attribute = structure(vec![
            string("IBusAttribute"),
            empty_attachments(),
            Value::U32(ATTR_UNDERLINE),
            Value::U32(UNDERLINE_SINGLE),
            Value::U32(0),
            Value::U32(chars),
        ]);
        attrs
            .append(Value::Value(Box::new(attribute)))
            .expect("an attribute fits an array of variants");
    }
    structure(vec![
        string("IBusAttrList"),
        empty_attachments(),
        Value::Array(attrs),
    ])
}

/// An `IBusText`, ready to be the argument of a signal such as `CommitText` or
/// `UpdatePreeditText`. With `underline` the whole text gets a single underline
/// (the word in progress).
pub fn ibus_text(text: &str, underline: bool) -> Value<'static> {
    let chars = text.chars().count() as u32;
    structure(vec![
        string("IBusText"),
        empty_attachments(),
        string(text),
        Value::Value(Box::new(attr_list(chars, underline))),
    ])
}

/// One toggle in the IBus panel menu.
pub struct Prop {
    /// Name IBus sends back in `PropertyActivate`.
    pub key: &'static str,
    pub label: &'static str,
    pub tooltip: &'static str,
    /// Short text for the panel indicator (may be empty).
    pub symbol: &'static str,
    pub checked: bool,
}

/// An `IBusText` as the value of a `v` field.
fn text_field(text: &str) -> Value<'static> {
    Value::Value(Box::new(ibus_text(text, false)))
}

/// An `IBusProperty` (a toggle), ready to be the argument of `UpdateProperty`.
pub fn property(p: &Prop) -> Value<'static> {
    structure(vec![
        string("IBusProperty"),
        empty_attachments(),
        string(p.key),
        Value::U32(PROP_TYPE_TOGGLE),
        text_field(p.label),
        string(""), // icon
        text_field(p.tooltip),
        Value::Bool(true), // sensitive
        Value::Bool(true), // visible
        Value::U32(if p.checked {
            PROP_STATE_CHECKED
        } else {
            PROP_STATE_UNCHECKED
        }),
        Value::Value(Box::new(prop_list(&[]))), // sub-properties: none
        text_field(p.symbol),
    ])
}

/// An `IBusPropList`, ready to be the argument of `RegisterProperties`.
pub fn prop_list(props: &[Prop]) -> Value<'static> {
    let mut items = Array::new(<Value<'static> as Type>::SIGNATURE); // av
    for p in props {
        items
            .append(Value::Value(Box::new(property(p))))
            .expect("a property fits an array of variants");
    }
    structure(vec![
        string("IBusPropList"),
        empty_attachments(),
        Value::Array(items),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::{serialized::Context, to_bytes, LE};

    fn sample(checked: bool) -> Prop {
        Prop {
            key: "vedic",
            label: "Vedic mode",
            tooltip: "tip",
            symbol: "ಕ",
            checked,
        }
    }

    #[test]
    fn ibus_text_has_the_signature_ibus_expects() {
        for underline in [false, true] {
            let v = ibus_text("ಕ", underline);
            assert_eq!(v.value_signature().to_string(), "(sa{sv}sv)");
        }
    }

    #[test]
    fn ibus_text_serializes_and_reads_back() {
        let ctxt = Context::new_dbus(LE, 0);
        let plain = ibus_text("ನಮಸ್ತೆ", false);
        let underlined = ibus_text("ನಮಸ್ತೆ", true);
        to_bytes(ctxt, &plain).expect("plain text serializes");
        let b = to_bytes(ctxt, &underlined).expect("underlined text serializes");
        let back: Value = b.deserialize().expect("reads back").0;
        assert_eq!(back.value_signature().to_string(), "(sa{sv}sv)");
        // Empty text and a long text are fine too.
        to_bytes(ctxt, &ibus_text("", true)).expect("empty text serializes");
        to_bytes(ctxt, &ibus_text(&"ಕ".repeat(500), true)).expect("long text serializes");
    }

    #[test]
    fn property_has_the_signature_ibus_expects() {
        for checked in [false, true] {
            let v = property(&sample(checked));
            assert_eq!(v.value_signature().to_string(), "(sa{sv}suvsvbbuvv)");
        }
    }

    #[test]
    fn prop_list_has_the_signature_ibus_expects() {
        let empty = prop_list(&[]);
        assert_eq!(empty.value_signature().to_string(), "(sa{sv}av)");
        let two = prop_list(&[sample(true), sample(false)]);
        assert_eq!(two.value_signature().to_string(), "(sa{sv}av)");
    }

    #[test]
    fn properties_serialize_and_read_back() {
        let ctxt = Context::new_dbus(LE, 0);
        let list = prop_list(&[sample(true), sample(false)]);
        let bytes = to_bytes(ctxt, &list).expect("a list serializes");
        let back: Value = bytes.deserialize().expect("reads back").0;
        assert_eq!(back.value_signature().to_string(), "(sa{sv}av)");
        let one = to_bytes(ctxt, &property(&sample(true))).expect("a property serializes");
        let back: Value = one.deserialize().expect("reads back").0;
        assert_eq!(back.value_signature().to_string(), "(sa{sv}suvsvbbuvv)");
        // An empty symbol and an empty label are fine too.
        let blank = Prop {
            key: "k",
            label: "",
            tooltip: "",
            symbol: "",
            checked: false,
        };
        to_bytes(ctxt, &property(&blank)).expect("a blank property serializes");
    }
}
