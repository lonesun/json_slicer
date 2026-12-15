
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
