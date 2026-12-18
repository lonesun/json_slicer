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
    ); consume_json(&cli); consume_yaml(&cli);



    if let Some(yaml) = cli.yaml.as_deref() {
        print_cmds(Cli::surface_command_line(yaml));
    }
}

/// Prints the original JSON text, newlines and whitespace included.
fn print_json_raw(json: &str) {
    println!("{}", json);
}

fn print_yaml_raw(yaml: &str) {
    println!("{yaml}");
}

fn consume_json(cli: &Cli) {
    if let Some(json) = cli.json.as_deref() {
        print_json_raw(json);
    }
}

fn consume_yaml(cli: &Cli) {
    if let Some(yaml) = cli.yaml.as_deref() {
        print_yaml_raw(yaml);
    }
}

fn print_cmds(cmds: Result<Vec<String>, serde_yaml::Error>) {
    match cmds {
        Ok(list) => { json_slicer::format::print_formatted(list); }
        //        let formatted = list
        //         .iter()
        //         .enumerate()
        //         .map(|(i, cmd)| format!("{}. {}", i + 1, cmd))
        //         .collect::<Vec<_>>()
        //         .join("\n");
        //     println!("{formatted}");
        // }
        Err(err) => eprintln!("Error parsing YAML: {err}"),
    }
}