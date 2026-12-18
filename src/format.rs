pub fn print_formatted(list: Vec<String>) {
    let formatted = list
        .iter()
        .enumerate()
        .map(|(i, cmd)| format!("{}. {}", i + 1, cmd))
        .collect::<Vec<_>>()
        .join("\n");
    println!("Commands:\n{formatted}");
}


/// Prints the original JSON text, newlines and whitespace included.
pub fn print_json_raw(json: &str) {
    println!("{}", json);
}

/// Prints the original YAML text.
pub fn print_yaml_raw(yaml: &str) {
    println!("{yaml}");
}
