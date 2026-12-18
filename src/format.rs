pub fn print_formatted(list: Vec<String>) {
    let formatted = list
        .iter()
        .enumerate()
        .map(|(i, cmd)| format!("{}. {}", i + 1, cmd))
        .collect::<Vec<_>>()
        .join("\n");
    println!("{formatted}");
}
