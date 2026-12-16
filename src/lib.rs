pub fn greet_user() {
    println!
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
    );
}

use serde_yaml::Value;

pub fn surface_command_line(yaml: &str) -> Result<Vec<String>, serde_yaml::Error> {
    let data: Value = serde_yaml::from_str(yaml)?;
    let mut commands = Vec::new();

    if let Some(requests) = data.get("requests").and_then(Value::as_sequence) {
        for req in requests {
            if let Some(responses) = req.get("response").and_then(Value::as_sequence) {
                for resp in responses {
                    if let Some(cmd) = resp
                        .get("toolSpecificData")
                        .and_then(|d| d.get("commandLine"))
                        .and_then(|c| c.get("original"))
                        .and_then(Value::as_str)
                    {
                        commands.push(cmd.to_owned());
                    }
                }
            }
        }
    }

    Ok(commands)
}
