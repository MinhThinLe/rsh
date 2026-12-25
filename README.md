> A simple shell

A dead simple shell (if you can even call it that), written in the Rust programming language (why the hell not).

It can:
- Spawn background processess 
- Spawn a forground process
- Understand built-in commands
    - `exit`
    - `list` (list running background processes)
    - `cd`
    - `help`
- Support (only) double quotes
- Set, unset environment variables witht the `export` and `unset` commands
- Read from environment variables
