//! Emits the named-fields schema table consumed by the `rtd-json` bridge.
//!
//! The table is a compact, deterministic JSON document describing every
//! canonical constructor and method: its wire identifier, result class, and
//! ordered fields (including flags words and presence conditions). The
//! hand-written `rtd-json` interpreter turns it into a full named-fields
//! codec, so agents can address any method without knowing TL wire details.
//!
//! The document is data only; it is written verbatim (no rustfmt) and compared
//! byte-for-byte by `verify`.

use crate::model::{Definition, Field, FieldKind, SchemaModel, TypeKind, TypeRef};
use crate::parse::Category;

/// Emits the schema JSON for the canonical schema.
///
/// # Errors
///
/// Returns a message when a field references an unmapped primitive type.
pub(crate) fn emit(schema: &SchemaModel) -> Result<String, String> {
    let mut constructors: Vec<&Definition> = schema
        .definitions
        .iter()
        .filter(|definition| definition.key.category == Category::Type)
        .collect();
    constructors.sort_by(|a, b| a.key.qname.cmp(&b.key.qname));
    let mut methods: Vec<&Definition> = schema
        .definitions
        .iter()
        .filter(|definition| definition.key.category == Category::Function)
        .collect();
    methods.sort_by(|a, b| a.key.qname.cmp(&b.key.qname));

    let mut out = String::new();
    out.push('{');
    out.push_str("\"layer\":");
    out.push_str(&schema.layer.to_string());
    out.push_str(",\"constructors\":[");
    for (index, definition) in constructors.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        emit_definition(&mut out, definition, true)?;
    }
    out.push_str("],\"methods\":[");
    for (index, definition) in methods.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        emit_definition(&mut out, definition, false)?;
    }
    out.push_str("]}");
    out.push('\n');
    Ok(out)
}

/// Emits one constructor or method object.
fn emit_definition(
    out: &mut String,
    definition: &Definition,
    constructor: bool,
) -> Result<(), String> {
    out.push_str("{\"n\":\"");
    out.push_str(&definition.key.qname);
    out.push_str("\",\"i\":");
    out.push_str(&definition.wire_id.to_string());
    if constructor {
        out.push_str(",\"c\":\"");
        out.push_str(&definition.result.qname);
        out.push('"');
    }
    out.push_str(",\"f\":[");
    for (index, field) in definition.fields.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        emit_field(out, field)?;
    }
    out.push_str("]}");
    Ok(())
}

/// Emits one field: a flags word or a typed value with an optional condition.
fn emit_field(out: &mut String, field: &Field) -> Result<(), String> {
    if field.kind == FieldKind::FlagsWord {
        out.push_str("{\"k\":\"w\",\"n\":\"");
        out.push_str(&field.name);
        out.push_str("\"}");
        return Ok(());
    }
    out.push_str("{\"k\":\"v\",\"n\":\"");
    out.push_str(&field.name);
    out.push_str("\",\"t\":");
    emit_type(out, &field.ty)?;
    if let Some(condition) = &field.condition {
        out.push_str(",\"c\":{\"w\":\"");
        out.push_str(&condition.word);
        out.push_str("\",\"b\":");
        out.push_str(&condition.bit.to_string());
        out.push_str(",\"p\":");
        out.push_str(if condition.presence_only {
            "true"
        } else {
            "false"
        });
        out.push('}');
    }
    out.push('}');
    Ok(())
}

/// Emits one type reference.
fn emit_type(out: &mut String, reference: &TypeRef) -> Result<(), String> {
    match reference.kind {
        TypeKind::GenericRef => out.push_str("{\"k\":\"obj\"}"),
        TypeKind::Primitive => {
            let code = match reference.qname.as_str() {
                "int" | "int32" | "Int" => "i32",
                "int53" | "int64" | "long" | "Long" => "i64",
                "double" | "Double" => "f64",
                "int128" => "i128",
                "int256" => "i256",
                "string" | "String" => "str",
                "bytes" | "Bytes" => "bytes",
                "bool" | "Bool" | "true" | "false" | "True" => "bool",
                "Object" => "obj",
                other => return Err(format!("unmapped primitive {other:?}")),
            };
            out.push_str("{\"k\":\"");
            out.push_str(code);
            out.push_str("\"}");
        }
        TypeKind::Named => {
            let kind = if reference.bare || reference.percent {
                "bare"
            } else {
                "box"
            };
            out.push_str("{\"k\":\"");
            out.push_str(kind);
            out.push_str("\",\"q\":\"");
            out.push_str(&reference.qname);
            out.push_str("\"}");
        }
        TypeKind::Vector => {
            let kind = if reference.qname == "vector" {
                "vbare"
            } else {
                "vec"
            };
            out.push_str("{\"k\":\"");
            out.push_str(kind);
            out.push_str("\",\"e\":");
            let element = reference
                .arg
                .as_ref()
                .ok_or_else(|| "vector without element".to_owned())?;
            emit_type(out, element)?;
            out.push('}');
        }
    }
    Ok(())
}
