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

const PATTERN: &[&[&str]] = &[ // =====================================================
	&["analytics", "engagement", "interactions_by_hour", "details", "type"],            // example.json schema
	&["analytics", "engagement", "interactions_by_hour", "details", "rate_per_minute"], // example.json (alt)
]; // =================================================================================

fn parse_inlet(value: &str) -> Result<String, String>
{ // --------------------------------------------------
    let value = value.trim();
	// ------------------------------------------------
    (!value.is_empty())
        .then(|| value.to_owned())
        .ok_or_else(|| "Provide a key path, please".into())
} // --------------------------------------------------

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[arg(short, long)]
    pub yaml: Option<String>,
    #[arg(short, long)]
    pub json: Option<String>,
	#[arg(short, long, conflicts_with = "inlets")]
	pub pattern: Option<usize>,
	#[arg(short, long, value_delimiter = ',', value_parser = parse_inlet)]
	pub inlets: Vec<String>
}

impl Cli
{ // -----------------------------------------------------------------------------------
	pub fn key(&self) -> Vec<String>
	{ // -------------------------------------------------------------------------------
		if !self.inlets.is_empty() { return self.inlets.clone(); }
		let Some(pattern) = PATTERN.get(self.pattern.unwrap_or(0)) else { return Vec::new(); };
		pattern.iter().map(|s| (*s).to_owned()).collect()
	} // -------------------------------------------------------------------------------
	pub fn surface_command_line(&self, yaml: &str) -> Result<Vec<String>, serde_yaml::Error>
	{ // -------------------------------------------------------------------------------
		let data: Value = serde_yaml::from_str(yaml)?;
		let key = self.key();
		let mut commands = Vec::new();
		if key.len() < 2 { return Ok(commands); }

		// note to friends/self:
		// Rust's grammar is a little peculiar, so wherever you encounter syntax like
		//     `if let Some(variable) = function()`
		// it really means "if Some[thing] results from function(), let variable = the result of function()",
		// or even just:
		//     - evaluate `function()` and check if a `Some` results.
		//     - assign the `Some` to the variable
		// --- afterthought:
		// would `if Some(function()) let variable = Some` be clearer for newbies and seniors alike?
		if let Some(requests) = recurse_yaml_dyn(data.get(&key[0]))
		{ // ---------------------------------------------------------------------------
			for req in requests
			{ // -----------------------------------------------------------------------
				if let Some(responses) = recurse_yaml_dyn(req.get(&key[1]))
				{ // -------------------------------------------------------------------
					for resp in responses
					{ // ---------------------------------------------------------------
						commands.extend(collect_yaml_strings(Some(resp), &key[2..]));




						
						/* ends: for-loop (resp in responses)                     -> */ } // 4. loop over each `response` JSON object
						/* ends: if let Some(responses)                           -> */ } // 3. run `get()` against `response` within the request
						/* ends: for-loop (req in requests)                       -> */ } // 2. loop over each request
						/* ends: data.get("requests") and its Value::as_sequence  -> */ } // 1. run `get()` against `data` for `requests` 

		Ok(commands) /* ends: surface_command_line(yaml) -> */ } /* ends: impl Cli -> */ }

/// Recursively follow a key path.
/// 
/// ---
/// This flattens sequences and returning scalar leaves as owned strings.
fn collect_yaml_strings(node: Option<&Value>, path: &[String]) -> Vec<String>
{ // -----------------------------------------------------------------------------------
	let Some(node) = node else { return Vec::new(); };
	// if there's a first key, follow it
	if let Some(key) = path.first()
	{ // -------------------------------------------------------------------------------
		return match node { // - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
			Value::Mapping(_) => collect_yaml_strings(node.get(key.as_str()), &path[1..]),
			Value::Sequence(values) => values
				.iter()
				.flat_map(|value| collect_yaml_strings(Some(value), path))
				.collect(),
			_ => Vec::new(),
		}; //- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
	} // -------------------------------------------------------------------------------

	// no more keys, collect scalar leaves
	match node {
		Value::String(value) => vec![value.clone()],
		Value::Number(value) => vec![value.to_string()],
		Value::Bool(value) => vec![value.to_string()],
		Value::Sequence(values) => values
			.iter()
			.flat_map(|value| collect_yaml_strings(Some(value), path))
			.collect(),
		_ => Vec::new(),
	}
}

/// `(WIP)` Helper to handle recursive YAML / JSON structures.
/// 
/// ---
/// A YAML or JSON data structure is not always a flat map, and yet `Value.as_sequence` and
/// `Value.as_str` only work on certain types, which means that a structure is baked into
/// specific forms unless a helper checks types first and supplies the correct method on `Value`.
/// 
/// ## Problem
/// In order to traverse nested structures safely, we need to check the type first.
/// ```rust,ignore
/// if let Some(v) = resp.get(x).and_then(Value.as_sequence);
/// ```
/// ## Better
/// ```rust,ignore
/// if let Some(v) = recurse_yaml_dyn(resp.get(x));
/// ```
fn recurse_yaml_dyn(node: Option<&Value>) -> Option<&[Value]>
{ // -----------------------------------------------------------------------------------
	let v = node?;
	     if v.is_sequence() { v.as_sequence().map(Vec::as_slice) }
	else if v.is_mapping()  { Some(std::slice::from_ref(v))      }
	else if v.is_string()   { Some(std::slice::from_ref(v))      }
	else if v.is_number()   { Some(std::slice::from_ref(v))      }
	else if v.is_bool()     { Some(std::slice::from_ref(v))      }
	else                    { None                               }
} // -----------------------------------------------------------------------------------
