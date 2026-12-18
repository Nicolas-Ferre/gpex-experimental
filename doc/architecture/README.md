# Architecture documentation

Other files hold one Mermaid diagram per `` ## `<folder>` `` section, showing the couplings
between the folder modules (`.rs` files and subfolders). An `a --> b` edge means module `a`
references module `b` (`mod b;` declarations excluded). Diagrams must match the code.

File structure and Mermaid syntax are strict: follow the existing files.
