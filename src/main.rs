fn main() {
    // print_json_raw(EXAMPLE_JSON);
    /* println!
    (
        "---------------------------------------------------------------------------------\n\
        Hello, world!\n\
        ---------------------------------------------------------------------------------\n\
        A JSON file is an expressive data format, but in many ways limited;\n\
        its structure is rigid and inflexible, because it relies on a fixed schema.\n\
        In circumstances where a section of the data needs to be separated from the rest,\n\
        it can be advantageous to first parse it into a different structure.\n\
        ---------------------------------------------------------------------------------\n\
        We'll therefore be leveraging the `serde` crate, which is just self-evident.\n\
        ... and `serde_yaml` for YAML output, plus `serde_json`, hehe.\n\
        ---------------------------------------------------------------------------------"
    ); */
    // deserialise_into_yaml(EXAMPLE_JSON);
    println!
    (
        "Great work!"
    );
    // serialise_into_json(&serde_yaml::from_str(EXAMPLE_JSON).unwrap());
    print_deserialised_to_original(&serde_yaml::from_str(EXAMPLE_YAML).unwrap())
}

const EXAMPLE_JSON: &str = include_str!("../example.json");
const EXAMPLE_YAML: &str = include_str!("../trimmed.yaml");

/// Prints the original JSON text, newlines and whitespace included.
fn print_json_raw(json: &str) {
    println!("{}", json);
}

fn deserialise_into_yaml(json_data: &str) {
    let yaml: serde_yaml::Value = serde_json::from_str(json_data).unwrap();
    println!("\n{}\n", serde_yaml::to_string(&yaml).unwrap());
}

/// Serialises YAML into JSON format, sans newlines and sans whitespace.
fn print_serialise_into_json(yaml: &serde_yaml::Value) {
    println!("{}", serde_json::to_string(&yaml).unwrap());
}

fn print_deserialised_to_original(yaml: &serde_yaml::Value) {
    let compressed_json = serde_json::to_string(&yaml).unwrap();

    // expand it out with its newlines and whitespace again:
    println!("{}", serde_json::to_string_pretty(&yaml).unwrap());
}
