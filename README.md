## Overview
This is just a mini utility script for safekeeping those important and useful commands that come up in the midst of a regular day's work.

It leverages the `clap` crate, and you can either provide your own custom key path, or use a preset pattern:

```bash
# looks in example.json for matches for root.entity.aspect.name and will print them to stdout
$ json_slicer --json example.json --inlets root,entity,aspect,name

# ergonomically populates the --inlets from a preset pattern
$ json_slicer --json example.json --pattern 0 # equivalent to `--inlets root,entity,aspect,name`
$ json_slicer --json example.json --pattern 1 # equivalent to `--inlets root,entity,aspect,other`
```

This enables you to extract specific nested fields easily. The first example will work on a JSON with that structure:

```jsonc
{
  "root": {
    "entity": {
      "aspect": {
        "name": "value", // hypothetical pattern 0
        "other": "data"  // hypothetical pattern 1
      }
    }
  }
}
```

In practice, the patterns will correspond to common nested structures you encounter. You can edit them in `lib.rs` to suit your needs. I provided an `example.json` file and some valid patterns in there, so you can try the presets out immediately before pointing the tool at your own data and defining your own patterns.

## How it helps
I created it because a lot of useful terminal interface commands always end up accumulating over the course of a project, and I got tired of losing track of them in a sea of JSON arrays. It's a small utility, but extremely handy for surfacing specific parts of the data quickly.

The most advantageous part is being able to save the parts of the data you care about in a readable format, so you can then discard the rest and reclaim your sanity lol.

Basically, YAML is easier to read and edit, so after converting JSON to YAML, you can quickly find and modify the parts you need, or just inspect them and keep them.

## Future plans
My other [`klask_make`](https://github.com/lonesun/klask_make) project uses the `klask` crate to transmute command-line input into a basic UI, which makes everything more interactive and approachable for non-technical users. I plan to add similar support here so that navigating JSON data becomes easier and more visual.
