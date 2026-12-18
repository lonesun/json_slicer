use clap::Parser;
use serde_yaml::Value;
pub mod format;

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
        ---------------------------------------------------------------------------------"
    );
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[arg(short, long)]
    pub yaml: Option<String>,
    #[arg(short, long)]
    pub json: Option<String>,
}

impl Cli
{ // -----------------------------------------------------------------------------------
    pub fn surface_command_line(yaml: &str) -> Result<Vec<String>, serde_yaml::Error>
	{ // -------------------------------------------------------------------------------
        let data: Value = serde_yaml::from_str(yaml)?;
        let mut commands = Vec::new();

	    if let Some(requests) = data.get("requests").and_then(Value::as_sequence)
		{ // ---------------------------------------------------------------------------
			for req in requests
			{ // -----------------------------------------------------------------------
			    if let Some(responses) = req.get("response").and_then(Value::as_sequence)
				{ // -------------------------------------------------------------------
					for resp in responses
					{ // ---------------------------------------------------------------
					    if let Some(cmd) = resp
							.get("toolSpecificData")
							.and_then(|d| d.get("commandLine"))
							.and_then(|c| c.get("original"))
							.and_then(Value::as_str)
						{ commands.push(cmd.to_owned());                                }
						/* end: for-loop (resp in responses)                         */ }
						/* end: if let Some(responses)                               */ }
						/* end: for-loop (req in requests)                           */ }
						/* end: data.get("requests") and its Value::as_sequence      */ }

        Ok(commands) /* end: surface_command_line(yaml) */ } /*end: impl Cli */ }
