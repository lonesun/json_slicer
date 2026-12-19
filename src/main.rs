use clap::Parser;
use json_slicer::Cli;

fn main() {
    println!(
        "------------------------------------------------------------------------------------\n\
        INTRODUCTION:\n\
        ------------------------------------------------------------------------------------\n\
        This program, as a cascade of helpers, has stops for processing JSON and YAML files.\n\
        It first parses the arguments provided to the (c)ommand-(l)ine (i)nterface; these\n\
        are assigned to the `cli` variable, so that subsequent code can use them.\n\
        ------------------------------------------------------------------------------------"
    ); let cli = Cli::parse();

    println!(
        "------------------------------------------------------------------------------------\n\
        CONSUMERS\n\
        ------------------------------------------------------------------------------------\n\
        Once the arguments have been parsed into the program, consumers run against them.\n\
        If you are running the program, this is where in the code that it happens.\n\
        ------------------------------------------------------------------------------------"
    ); let content_json = consume_json(&cli); let content_yaml = consume_yaml(&cli);

    println!(
        "------------------------------------------------------------------------------------\n\
        FUNCTIONALITY\n\
        ------------------------------------------------------------------------------------\n\
        Once the program has the data, it can process it. This is where YAML is handled and\n\
        commands are extracted."
    ); let live_json = do_if_some_json(content_json); do_if_some_yaml(&cli, live_json);


}

fn do_if_some_yaml(cli: &Cli, content: Option<String>)
{ // -----------------------------------------------
    if let Some(yaml) = content.as_deref()
    { print_cmds(cli.surface_command_line(yaml)); }
} // -----------------------------------------------

fn do_if_some_json(content: Option<String>) -> Option<String>
{ // ---------------------------------------------------------------------
    if let Some(json) = content.as_deref()
    { // =================================================================
        // let yaml: serde_yaml::Value = serde_json::from_str(json).unwrap();
        // println!("\n{}\n", serde_yaml::to_string(&yaml).unwrap()); (optional: uncomment to print the whole YAML result)
        Some(json.to_string())
     } else { None }
} // ---------------------------------------------------------------------

fn consume_json(cli: &Cli) -> Option<String>
{ // -----------------------------------------------
    if let Some(json) = cli.json.as_deref()
    { let content = std::fs::read_to_string(json).unwrap(); Some(content) } else { None }
} // -----------------------------------------------

fn consume_yaml(cli: &Cli) -> Option<String>
{ // -----------------------------------------------
    if let Some(yaml) = cli.yaml.as_deref()
    { let content = std::fs::read_to_string(yaml).unwrap(); Some(content) } else { None }
} // -----------------------------------------------

/// Prints a **list of commands**, or else errors, from `Cli::surface_command_line()`.
/// 
/// ---
/// ## Usage
/// The `print_formatted()` function consumes the list of commands, printing them nicely.
/// Uniquely, it accepts the result of YAML parsing directly, instead of requiring an
/// intermediate step of assigning the result to a variable.
/// 
/// ```rust
/// print_cmds(Cli::surface_command_line(yaml));
/// // returns a Result<Vec<String> (Ok) or a serde_yaml::Error (Err)
/// ```
/// 
/// In order to evolve and/or maintain the function, the result of `surface_command_line(yaml)`
/// should be borne in mind. This could probably be handled in a more modular manner, but it's
/// probably worthwhile to gain exposure to functions which consume (as a parameter)
/// the output of other functions.
/// 
/// ## Notes
/// Once the `Vec<String>` is obtained, it finally is assigned, via `Ok()`, to the
/// variable `list`.
fn print_cmds(cmds: Result<Vec<String>, serde_yaml::Error>)
{ // -----------------------------------------------------------------------------
    match cmds
    { // -------------------------------------------------------------------------
        Ok(list) => { json_slicer::format::print_formatted(list); }
        Err(err) => eprintln!("Error parsing YAML: {err}"),
    } // -------------------------------------------------------------------------
}

fn print_raw(cli: &Cli)
{ // ----------------------------------------------------------------------------------------------
    // assign content from files to local vars
    let json_content = std::fs::read_to_string(cli.json.as_deref().unwrap()).unwrap();
    let yaml_content = std::fs::read_to_string(cli.yaml.as_deref().unwrap()).unwrap();
    // print raw JSON and YAML
    json_slicer::format::print_json_raw(&json_content);
    json_slicer::format::print_yaml_raw(&yaml_content);
} // ----------------------------------------------------------------------------------------------
