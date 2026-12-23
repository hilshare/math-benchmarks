//! The text of the inputs files. Floats are written as their bits, so a file holds the exact
//! value with no decimal rounding.

use crate::tasks::{Array, Category, Values};

use core::fmt::Write;

const VALUES_PER_LINE: usize = 8;

/// Writes `elements` eight to a line, each followed by a comma.
fn element_lines(text: &mut String, elements: &[String]) {
    for line in elements.chunks(VALUES_PER_LINE) {
        let _ = writeln!(text, "    {},", line.join(", "));
    }
}

/// `src/inputs.rs` of the Rust app of `category`.
pub fn rust(category: &Category) -> String {
    let mut text = format!(
        "//! The inputs and the f64 expected values of the {} checks. generator/ writes this file: don't edit it.\n\n",
        category.name
    );
    text.push_str("#![allow(dead_code)]\n\n");
    let _ = writeln!(
        text,
        "pub const CALL_COUNT: usize = {};",
        category.call_count
    );
    for Array { name, values } in &category.arrays {
        let (element_type, elements): (&str, Vec<String>) = match values {
            Values::Single(values) => (
                "f32",
                values
                    .iter()
                    .map(|value| format!("f32::from_bits(0x{:08X})", value.to_bits()))
                    .collect(),
            ),
            Values::Double(values) => (
                "f64",
                values
                    .iter()
                    .map(|value| format!("f64::from_bits(0x{:016X})", value.to_bits()))
                    .collect(),
            ),
            Values::Fixed(values) => (
                "i32",
                values.iter().map(|value| value.to_string()).collect(),
            ),
        };
        let _ = writeln!(
            text,
            "\npub static {}: [{element_type}; {}] = [",
            name.to_uppercase(),
            elements.len()
        );
        element_lines(&mut text, &elements);
        text.push_str("];\n");
    }
    text
}

/// `inputs.h` of the C++ app of `category`.
pub fn cpp(category: &Category) -> String {
    let mut text = format!(
        "// The inputs and the f64 expected values of the {} checks. generator/ writes this file: don't edit it.\n\n",
        category.name
    );
    text.push_str("#ifndef MATH_BENCHMARKS_INPUTS_H\n#define MATH_BENCHMARKS_INPUTS_H\n\n");
    text.push_str("#include <bit>\n#include <stdint.h>\n\nnamespace {\n\n");
    let _ = writeln!(
        text,
        "constexpr uint32_t call_count = {};",
        category.call_count
    );
    for Array { name, values } in &category.arrays {
        let (element_type, elements): (&str, Vec<String>) = match values {
            Values::Single(values) => (
                "float",
                values
                    .iter()
                    .map(|value| format!("std::bit_cast<float>(0x{:08X}u)", value.to_bits()))
                    .collect(),
            ),
            Values::Double(values) => (
                "double",
                values
                    .iter()
                    .map(|value| format!("std::bit_cast<double>(0x{:016X}ull)", value.to_bits()))
                    .collect(),
            ),
            Values::Fixed(values) => (
                "int32_t",
                values.iter().map(|value| value.to_string()).collect(),
            ),
        };
        let _ = writeln!(
            text,
            "\nconstexpr {element_type} {name}[{}] = {{",
            elements.len()
        );
        element_lines(&mut text, &elements);
        text.push_str("};\n");
    }
    text.push_str("\n}  // namespace\n\n#endif\n");
    text
}
