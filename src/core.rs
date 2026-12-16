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
pub enum Types {
    String(String),
    Int(usize),
    Vector(Vec<String>),
}

pub trait Core {
    type LoadReturn;
    type Return;

    fn load(&self) -> Self::LoadReturn;
    fn write(&self, content: &HashMap<String, Types>) -> Self::Return;
    fn add(&self, content: &HashMap<String, Types>) -> Self::Return;
    fn del(&self, content: &String) -> Self::Return;
}

pub trait Unwrap {
    fn as_string(&self) -> Result<&str, ()>;
    fn as_int(&self) -> Result<&usize, ()>;
    fn as_vec(&self) -> Result<&Vec<String>, ()>;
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
    type LoadReturn = Option<HashMap<String, Types>>;
    type Return = Result<(), io::Error>;

    fn load(&self) -> Self::LoadReturn {
        match fs::read_to_string(&self.path) {
            Ok(v) => {
                let data: Vec<&str> = v.split('\n').collect();
                let mut res: HashMap<String, Types> = HashMap::new();

                for i in data {
                    if i.contains("=") {
                        let r: Vec<&str> = i.split('=').collect();

                        if r[1].starts_with('[') && r[1].ends_with(']') {
                            let tmp: Vec<&str> = r[1].split(['[', ']', ',', ' ']).collect();
                            let mut re: Vec<String> = Vec::new();

                            for i in tmp {
                                if i != "" {
                                    re.push(i.to_string());
                                }
                            }
                            res.insert(r[0].to_string(), Types::Vector(re));
                        } else if let Ok(i) = r[1].parse::<usize>() {
                            res.insert(r[0].to_string(), Types::Int(i));
                        } else {
                            res.insert(r[0].to_string(), Types::String(r[1].to_string()));
                        }
                    }
                }

                Some(res)
            }
            Err(_) => None,
        }
    }
    fn write(&self, content: &HashMap<String, Types>) -> Self::Return {
        let mut res: String = String::new();

        for i in content {
            match i.1 {
                Types::Int(v) => res.push_str(&format!("{}={}\n", i.0, v).to_string()),
                Types::String(v) => res.push_str(&format!("{}={}\n", i.0, v).to_string()),
                Types::Vector(v) => {
                    let mut str: String = String::from(format!("{}=[", i.0));
                    for i in 0..v.len() {
                        if i == v.len() - 1 {
                            str.push_str(&format!("{}]\n", &v[i]).to_string());
                        } else {
                            str.push_str(&format!("{}, ", &v[i]).to_string());
                        }
                    }
                    res.push_str(&str);
                }
            }
        }

        match fs::write(&self.path, res) {
            Ok(()) => Ok(()),
            Err(v) => Err(v),
        }
    }
    fn add(&self, content: &HashMap<String, Types>) -> Self::Return {
        let mut data: HashMap<String, Types> = self.load().unwrap();

        for i in content {
            let k = i.0.clone();
            let v = i.1.clone();
            data.insert(k, v);
        }

        self.write(&data)
    }
    fn del(&self, content: &String) -> Self::Return {
        let mut data: HashMap<String, Types> = self.load().unwrap();

        if data.contains_key(content) {
            data.remove(content);
        }

        self.write(&data)
    }
}

impl Core for EquText {
    type LoadReturn = HashMap<String, Types>;
    type Return = String;

    fn load(&self) -> Self::LoadReturn {
        let data: Vec<&str> = self.text.split('\n').collect();
        let mut res: HashMap<String, Types> = HashMap::new();

        for i in data {
            if i.contains("=") {
                let r: Vec<&str> = i.split('=').collect();

                if r[1].starts_with('[') && r[1].ends_with(']') {
                    let tmp: Vec<&str> = r[1].split(['[', ']', ',', ' ']).collect();
                    let mut re: Vec<String> = Vec::new();

                    for i in tmp {
                        if i != "" {
                            re.push(i.to_string());
                        }
                    }
                    res.insert(r[0].to_string(), Types::Vector(re));
                } else if let Ok(i) = r[1].parse::<usize>() {
                    res.insert(r[0].to_string(), Types::Int(i));
                } else {
                    res.insert(r[0].to_string(), Types::String(r[1].to_string()));
                }
            }
        }

        res
    }
    fn write(&self, content: &HashMap<String, Types>) -> Self::Return {
        let mut res: String = String::new();

        for i in content {
            match i.1 {
                Types::Int(v) => res.push_str(&format!("{}={}\n", i.0, v).to_string()),
                Types::String(v) => res.push_str(&format!("{}={}\n", i.0, v).to_string()),
                Types::Vector(v) => {
                    let mut str: String = String::from(format!("{}=[", i.0));
                    for i in 0..v.len() {
                        if i == v.len() - 1 {
                            str.push_str(&format!("{}]\n", &v[i]).to_string());
                        } else {
                            str.push_str(&format!("{}, ", &v[i]).to_string());
                        }
                    }
                    res.push_str(&str);
                }
            }
        }

        res
    }
    fn add(&self, content: &HashMap<String, Types>) -> Self::Return {
        let mut data: HashMap<String, Types> = self.load();

        for i in content {
            let k = i.0.clone();
            let v = i.1.clone();
            data.insert(k, v);
        }

        self.write(&data)
    }
    fn del(&self, content: &String) -> Self::Return {
        let mut data: HashMap<String, Types> = self.load();

        if data.contains_key(content) {
            data.remove(content);
        }

        self.write(&data)
    }
}

impl Unwrap for Types {
    fn as_string(&self) -> Result<&str, ()> {
        if let Types::String(str) = self {
            Ok(str)
        } else {
            Err(())
        }
    }

    fn as_int(&self) -> Result<&usize, ()> {
        if let Types::Int(str) = self {
            Ok(str)
        } else {
            Err(())
        }
    }

    fn as_vec(&self) -> Result<&Vec<String>, ()> {
        if let Types::Vector(str) = self {
            Ok(str)
        } else {
            Err(())
        }
    }
}
