## EQU (equ)

Equ is a simple data package for Rust by w1n4a.
It has EquFile (data in a file) and EquText (data in a variable).


## EquFile

```rust
    use equ::{Core, EquFile};

    fn main() {
        let data = EquFile::new("safe.dat"); //new struct
    }
```

## EquText

```rust
    use equ::{Core, EquText};

    fn main() {
        let data = EquText::new("key=value"); //new struct
    }
```

## Core

## `load` - loads file data as HashMap:

```rust
    use equ::{Core, EquFile};

    fn main() {
        let files = EquFile::new("safe.dat"); //new struct
        let res = files.load().unwrap(); //HashMap
    }
```

## `write` - writes content (HashMap) to file:

```rust
    use equ::{Core, EquFile};
    use std::collections::HashMap;

    fn main() {
        let files = EquFile::new("safe.dat"); //new struct

        let mut hm: HashMap<String, String> = HashMap::new();
        hm.insert("Key".to_string(), Types::String("Value".to_string()));
        hm.insert("Key2".to_string()), Types::Int(12));
        hm.insert("Key3".to_string()), Types::Vector(vec!["Value".to_string(), "Value2".to_string()]));
        
        files.write(&hm).unwrap(); //write
    }
```

## `add` - adds content (HashMap) to file:

```rust
    use equ::{Core, EquFile};
    use std::collections::HashMap;

    fn main() {
        let files = EquFile::new("safe.dat"); //new struct

        let mut hm: HashMap<String, Types> = HashMap::new();
        hm.insert("Key".to_string()), Types::String("Value".to_string()));
        
        files.add(&hm).unwrap(); //add
    }
```

## `del` - dels content (HashMap) to file:

```rust
    use equ::{Core, EquFile};
    use std::collections::HashMap;

    fn main() {
        let files = EquFile::new("safe.dat"); //new struct

        let mut hm: HashMap<String, Types> = HashMap::new();
        hm.insert("Key3".to_string()), Types::Int(12));
        
        files.del(&hm).unwrap(); //del
    }
```

## License:
* Project uses **Mit** license.
