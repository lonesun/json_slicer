## Overview
This is just a mini utility script for safekeeping those important and useful commands that come up in the midst of a regular day's work.

It helps quickly convert between JSON and YAML formats, which is mainly useful when working with JSON data, since JSON is otherwise tedious and fragile to edit manually.

I created it because a lot of useful terminal interface commands always end up accumulating over the course of a project, and I got tired of losing track of them in a sea of JSON arrays. It's a small utility, but extremely handy for surfacing specific parts of the data quickly.

The most advantageous part is being able to save the parts of the data you care about in a readable format, so you can then discard the rest and reclaim your sanity lol.

Basically, YAML is easier to read and edit, so after converting JSON to YAML, you can quickly find and modify the parts you need, or just inspect them and keep them.

```rust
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
```

Then, over in `main.rs`:

```rust
let cmds = json_slicer::surface_command_line(RAW_YAML);
let list = cmds.unwrap();
let list = list.iter().enumerate().map(|(i, cmd)| format!("{}. {}", i + 1, cmd)).collect::<Vec<_>>().join("\n");

println!("{}", list);
```
