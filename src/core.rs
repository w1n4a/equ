#![allow(dead_code)]

use std::collections::HashMap;
use std::fmt::Debug;
use std::fs;
use std::io;

#[derive(Debug, Clone)]
pub struct EquFile {
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct EquText {
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum ValueType {
    ValString(String),
    ValInt(usize),
    ValVector(Vec<String>),
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum KeyType {
    KeyString(String),
    KeyInt(usize),
}

pub trait Core {
    type LoadReturn;
    type Return;

    fn load(&self) -> Self::LoadReturn;
    fn write(&self, content: &HashMap<KeyType, ValueType>) -> Self::Return;
    fn add(&self, content: &HashMap<KeyType, ValueType>) -> Self::Return;
    fn del(&self, content: &KeyType) -> Self::Return;
}

pub trait Form {
    fn to_key(&self) -> KeyType;
    fn to_val(&self) -> ValueType;
}

impl EquFile {
    pub fn new(path: &str) -> Self {
        Self {
            path: path.to_string(),
        }
    }
}

impl EquText {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
        }
    }
}

impl Core for EquFile {
    type LoadReturn = Option<HashMap<KeyType, ValueType>>;
    type Return = Result<(), io::Error>;

    fn load(&self) -> Self::LoadReturn {
        match fs::read_to_string(&self.path) {
            Ok(v) => {
                let data: Vec<&str> = v.split('\n').collect();
                let mut res: HashMap<KeyType, ValueType> = HashMap::new();

                for i in data {
                    if i.contains("=") {
                        let r: Vec<&str> = i.split('=').collect();

                        let value = if r[1].trim().starts_with('[') && r[1].trim().ends_with(']') {
                            let tmp: Vec<&str> = r[1].split(['[', ']', ',', ' ']).collect();
                            let mut re: Vec<String> = Vec::new();

                            for i in tmp {
                                if i != "" {
                                    re.push(i.trim().to_string());
                                }
                            }
                            ValueType::ValVector(re)
                        } else if let Ok(i) = r[1].trim().parse::<usize>() {
                            ValueType::ValInt(i)
                        } else {
                            ValueType::ValString(r[1].trim().to_string())
                        };

                        let key = if let Ok(i) = r[0].trim().parse::<usize>() {
                            KeyType::KeyInt(i)
                        } else {
                            KeyType::KeyString(r[0].trim().to_string())
                        };

                        res.insert(key, value);
                    }
                }

                Some(res)
            }
            Err(_) => None,
        }
    }
    fn write(&self, content: &HashMap<KeyType, ValueType>) -> Self::Return {
        let mut res: String = String::new();

        for i in content {
            let value = match i.1 {
                ValueType::ValInt(v) => v.to_string(),
                ValueType::ValString(v) => v.clone(),
                ValueType::ValVector(v) => {
                    let mut star: String = String::from("[");
                    for i in 0..v.len() {
                        if i == v.len() - 1 {
                            star.push_str(&format!("{}]", &v[i]).to_string());
                        } else {
                            star.push_str(&format!("{}, ", &v[i]).to_string());
                        }
                    }
                    star
                }
            };

            let key = match i.0 {
                KeyType::KeyInt(v) => v.to_string(),
                KeyType::KeyString(v) => v.to_string(),
            };

            res.push_str(&format!("{}={}\n", key, value));
        }

        fs::write(&self.path, res)
    }
    fn add(&self, content: &HashMap<KeyType, ValueType>) -> Self::Return {
        let mut data: HashMap<KeyType, ValueType> = self.load().unwrap();

        for i in content {
            let k = i.0.clone();
            let v = i.1.clone();
            data.insert(k, v);
        }

        self.write(&data)
    }
    fn del(&self, content: &KeyType) -> Self::Return {
        let mut data: HashMap<KeyType, ValueType> = self.load().unwrap();

        if data.contains_key(content) {
            data.remove(content);
        }

        self.write(&data)
    }
}

impl Core for EquText {
    type LoadReturn = HashMap<KeyType, ValueType>;
    type Return = String;

    fn load(&self) -> Self::LoadReturn {
        let data: Vec<&str> = self.text.split('\n').collect();
        let mut res: HashMap<KeyType, ValueType> = HashMap::new();

        for i in data {
            if i.contains("=") {
                let r: Vec<&str> = i.split('=').collect();

                let value = if r[1].trim().starts_with('[') && r[1].trim().ends_with(']') {
                    let tmp: Vec<&str> = r[1].split(['[', ']', ',', ' ']).collect();
                    let mut re: Vec<String> = Vec::new();

                    for i in tmp {
                        if i != "" {
                            re.push(i.trim().to_string());
                        }
                    }
                    ValueType::ValVector(re)
                } else if let Ok(i) = r[1].trim().parse::<usize>() {
                    ValueType::ValInt(i)
                } else {
                    ValueType::ValString(r[1].trim().to_string())
                };

                let key = if let Ok(i) = r[0].trim().parse::<usize>() {
                    KeyType::KeyInt(i)
                } else {
                    KeyType::KeyString(r[0].trim().to_string())
                };

                res.insert(key, value);
            }
        }
        res
    }
    fn write(&self, content: &HashMap<KeyType, ValueType>) -> Self::Return {
        let mut res: String = String::new();

        for i in content {
            let value = match i.1 {
                ValueType::ValInt(v) => v.to_string(),
                ValueType::ValString(v) => v.clone(),
                ValueType::ValVector(v) => {
                    let mut star: String = String::from("[");
                    for i in 0..v.len() {
                        if i == v.len() - 1 {
                            star.push_str(&format!("{}]", &v[i]).to_string());
                        } else {
                            star.push_str(&format!("{}, ", &v[i]).to_string());
                        }
                    }
                    star
                }
            };

            let key = match i.0 {
                KeyType::KeyInt(v) => v.to_string(),
                KeyType::KeyString(v) => v.to_string(),
            };

            res.push_str(&format!("{}={}\n", key, value));
        }

        res
    }
    fn add(&self, content: &HashMap<KeyType, ValueType>) -> Self::Return {
        let mut data: HashMap<KeyType, ValueType> = self.load();

        for i in content {
            let k = i.0.clone();
            let v = i.1.clone();
            data.insert(k, v);
        }

        self.write(&data)
    }
    fn del(&self, content: &KeyType) -> Self::Return {
        let mut data: HashMap<KeyType, ValueType> = self.load();

        if data.contains_key(content) {
            data.remove(content);
        }

        self.write(&data)
    }
}

impl ValueType {
    pub fn as_string(&self) -> Result<&str, ()> {
        if let ValueType::ValString(str) = self {
            Ok(str)
        } else {
            Err(())
        }
    }

    pub fn as_int(&self) -> Result<&usize, ()> {
        if let ValueType::ValInt(str) = self {
            Ok(str)
        } else {
            Err(())
        }
    }

    pub fn as_vec(&self) -> Result<&Vec<String>, ()> {
        if let ValueType::ValVector(str) = self {
            Ok(str)
        } else {
            Err(())
        }
    }
}

impl KeyType {
    pub fn as_string(&self) -> Result<&str, ()> {
        if let KeyType::KeyString(str) = self {
            Ok(str)
        } else {
            Err(())
        }
    }

    pub fn as_int(&self) -> Result<&usize, ()> {
        if let KeyType::KeyInt(str) = self {
            Ok(str)
        } else {
            Err(())
        }
    }
}

impl Form for usize {
    fn to_key(&self) -> KeyType {
        KeyType::KeyInt(*self)
    }

    fn to_val(&self) -> ValueType {
        ValueType::ValInt(*self)
    }
}

impl Form for String {
    fn to_key(&self) -> KeyType {
        KeyType::KeyString(self.clone())
    }

    fn to_val(&self) -> ValueType {
        ValueType::ValString(self.clone())
    }
}

impl Form for &str {
    fn to_key(&self) -> KeyType {
        KeyType::KeyString(self.to_string())
    }

    fn to_val(&self) -> ValueType {
        ValueType::ValString(self.to_string())
    }
}
