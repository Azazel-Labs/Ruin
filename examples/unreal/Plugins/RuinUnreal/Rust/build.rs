//! Writes the C++ half of Ferreal's glue into the plugin's module (../Source/RuinUnreal).

fn main() {
    ferreal_build::Module::new("RuinUnreal")
        .output("../Source/RuinUnreal")
        .run();
}
