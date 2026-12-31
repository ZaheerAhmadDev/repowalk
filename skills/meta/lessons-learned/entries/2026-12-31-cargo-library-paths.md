# Cargo may split dependency artifacts across directories

The search comparison found both direct libraries in Cargo JSON but rustc still reported E0463 on Rust 1.101.0. Passing just Serde's directory lost transitive libraries and derive macros. Supply the distinct dependency directories from the resolved artifacts and pass direct libraries by their reported paths. Re-run the paired assertions, including accented names, before using the measurements.
