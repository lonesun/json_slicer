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

const ROOT: &str = "analytics";
const ROOT_SUB: &str = "engagement";
const ROOT_SUB_SUB: &str = "interactions_by_hour";
const ROOT_SUB_SUB_SUB: &str = "details";
const ROOT_SUB_SUB_SUB_SUB: &str = "rate_per_minute";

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

		// note to friends/self:
		// Rust's grammar is a little peculiar, so wherever you encounter syntax like
		//     `if let Some(variable) = function()`
		// it really means "if Some[thing] results from function(), let variable = the result of function()",
		// or even just:
		//     - evaluate `function()` and check if a `Some` results.
		//     - assign the `Some` to the variable
		// --- afterthought:
		// would `if Some(function()) let variable = Some` be clearer for newbies and seniors alike?
		if let Some(requests) = data.get(ROOT).and_then(Value::as_sequence)
		{ // ---------------------------------------------------------------------------
			for req in requests
			{ // -----------------------------------------------------------------------
				if let Some(responses) = req.get(ROOT_SUB).and_then(Value::as_sequence)
				{ // -------------------------------------------------------------------
					for resp in responses
					{ // ---------------------------------------------------------------
					    if let Some(cmd) = resp
							.get(ROOT_SUB_SUB)
							.and_then(|d| d.get(ROOT_SUB_SUB_SUB))
							.and_then(|c| c.get(ROOT_SUB_SUB_SUB_SUB))
							.and_then(Value::as_str)
						{ commands.push(cmd.to_owned());                                } // 5. push each `toolSpecificData.commandLind.original` into the `Vec::new()` named `commands`
						/* ends: for-loop (resp in responses)                     -> */ } // 4. loop over each `response` JSON object
						/* ends: if let Some(responses)                           -> */ } // 3. run `get()` against `response` within the request
						/* ends: for-loop (req in requests)                       -> */ } // 2. loop over each request
						/* ends: data.get("requests") and its Value::as_sequence  -> */ } // 1. run `get()` against `data` for `requests` 

		Ok(commands) /* ends: surface_command_line(yaml) -> */ } /* ends: impl Cli -> */ }
