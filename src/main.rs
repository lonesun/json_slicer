fn main() {


    // print_json_raw(RAW_JSON);


    json_slicer::greet_user();


    let cmds = json_slicer::surface_command_line(RAW_YAML);


    let list = cmds.unwrap();


    let list = list.iter().enumerate().map(|(i, cmd)| format!("{}. {}", i + 1, cmd)).collect::<Vec<_>>().join("\n");


    // println!("{:#?}", cmds);
    println!("{}", list);



    // todo: migrate these methods into a prelude group of some sort
    // deserialise_into_yaml(RAW_JSON);
    // serialise_into_json(&serde_yaml::from_str(RAW_JSON).unwrap());
    // print_deserialised_to_original(&serde_yaml::from_str(RAW_YAML).unwrap())
}



const RAW_JSON: &str = include_str!("../inbox/raw.json");
const RAW_YAML: &str = include_str!("../inbox/raw.yaml");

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
