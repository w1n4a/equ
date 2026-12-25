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
    use equ::{Core, EquFile, Form, KeyType, ValueType};
    use std::collections::HashMap;

    fn main() {
        let files = EquFile::new("safe.dat"); //new struct

        let mut hm: HashMap<KeyType, ValueType> = HashMap::new();
        hm.insert("Key".to_key(), "Value".to_val());
        hm.insert("Key2".to_key()), 12.to_val());
        hm.insert("Key3".to_key()), Types::Vector(vec!["Value".to_string(), "Value2".to_string()]));
        
        files.write(&hm).unwrap(); //write
    }
```

## `add` - adds content (HashMap) to file:

```rust
    use equ::{Core, EquFile, Form, KeyType, ValueType};
    use std::collections::HashMap;

    fn main() {
        let files = EquFile::new("safe.dat"); //new struct

        let mut hm: HashMap<KeyType, ValueType> = HashMap::new();
        hm.insert("Key".to_key(), "Value".to_val());
        
        files.add(&hm).unwrap(); //write
    }
```

## `del` - dels content (HashMap) to file:

```rust
    use equ::{Core, EquFile, Form, KeyType, ValueType};
    use std::collections::HashMap;

    fn main() {
        let files = EquFile::new("safe.dat"); //new struct

        let mut hm: HashMap<KeyType, ValueType> = HashMap::new();
        hm.insert("Key".to_key(), 13.to_val());
        
        files.del(&hm).unwrap(); //write
    }
```

## License:
* Project uses **Mit** license.
