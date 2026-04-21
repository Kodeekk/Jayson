use serde_json::Value;
use std::{collections::HashMap, env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let mut output = None;
    let mut inputs = Vec::new();
    let mut to_stdout = false;
    let mut i = 0;

    while i < args.len() {
        if args[i] == "--help" || args[i] == "-h" {
            print_help();
            return;
        } else if args[i] == "--tostdout" {
            to_stdout = true;
            i += 1;
        } else if args[i] == "--output" {
            output = args.get(i + 1).map(|s| s.as_str());
            i += 2;
        } else {
            inputs.push(args[i].as_str());
            i += 1;
        }
    }

    if inputs.is_empty() {
        eprintln!("Usage: jayson [--output <file.json>] <file.jayson> [<file.jayson>...]");
        eprintln!("Try 'jayson --help' for more information.");
        std::process::exit(1);
    }

    if inputs.len() > 1 && output.is_some() {
        eprintln!("Cannot use --output with multiple inputs");
        std::process::exit(1);
    }

    if to_stdout && output.is_some() {
        eprintln!("Cannot use --tostdout with --output");
        std::process::exit(1);
    }

    if to_stdout && inputs.len() > 1 {
        eprintln!("Cannot use --tostdout with multiple inputs");
        std::process::exit(1);
    }

    for input_str in inputs {
        let input = Path::new(input_str);
        if input.extension().and_then(|e| e.to_str()) != Some("jayson") {
            eprintln!("Expected a .jayson file: {}", input_str);
            std::process::exit(1);
        }

        let src = fs::read_to_string(input).unwrap_or_else(|e| panic!("{e}"));
        let base_dir = input.parent().unwrap_or_else(|| Path::new("."));
        let (imports, preprocessed) = preprocess(&src, base_dir);
        let mut value: Value = serde_json::from_str(&preprocessed).expect("Invalid JSON");

        if let Value::Object(ref mut map) = value {
            for (name, import_value) in imports {
                map.insert(name, import_value);
            }
        }

        let root = value.clone();
        resolve(&mut value, &root);

        let json_output = serde_json::to_string_pretty(&value).unwrap();

        if to_stdout {
            println!("{}", json_output);
        } else {
            let out = output.map(|s| Path::new(s).to_path_buf()).unwrap_or_else(|| input.with_extension("json"));
            fs::write(&out, json_output).unwrap();
            println!("Written to {}", out.display());
        }
    }
}

fn preprocess(src: &str, base_dir: &Path) -> (HashMap<String, Value>, String) {
    let mut imports = HashMap::new();
    let mut result = String::new();
    let mut chars = src.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '"' {
            let mut str_content = String::new();
            let mut has_interpolation = false;

            while let Some(c) = chars.next() {
                if c == '\\' {
                    if let Some(escaped) = chars.next() {
                        str_content.push(c);
                        str_content.push(escaped);
                    }
                } else if c == '"' {
                    break;
                } else if c == '$' && chars.peek() == Some(&'{') {
                    has_interpolation = true;
                    str_content.push(c);
                } else {
                    str_content.push(c);
                }
            }

            if has_interpolation {
                result.push_str(&format!("{{\"$interpolate\":\"{}\"}}", str_content.replace('\\', "\\\\").replace('"', "\\\"")));
            } else {
                result.push('"');
                result.push_str(&str_content);
                result.push('"');
            }
        } else if ch == '/' && chars.peek() == Some(&'/') {
            chars.next();
            while chars.next_if(|&c| c != '\n').is_some() {}
            result.push('\n');
        } else if ch == '/' && chars.peek() == Some(&'*') {
            chars.next();
            while let Some(c) = chars.next() {
                if c == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    break;
                }
            }
            result.push(' ');
        } else if ch == 'i' {
            let pos: String = chars.clone().take(6).collect();
            if pos.starts_with("mport(") {
                for _ in 0..6 { chars.next(); }
                while chars.peek().map_or(false, |c| c.is_whitespace()) { chars.next(); }
                if chars.peek() == Some(&'"') {
                    chars.next();
                    let mut path = String::new();
                    while let Some(c) = chars.next() {
                        if c == '"' { break; }
                        path.push(c);
                    }
                    while chars.peek().map_or(false, |c| c.is_whitespace() || *c == ',') { chars.next(); }
                    let mut name = String::new();
                    while let Some(&c) = chars.peek() {
                        if c.is_alphanumeric() || c == '_' {
                            name.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    while chars.peek() != Some(&')') { chars.next(); }
                    chars.next();

                    let import_path = base_dir.join(&path);
                    let imported = fs::read_to_string(&import_path)
                        .unwrap_or_else(|_| panic!("Failed to import: {}", import_path.display()));
                    let (_, imported_preprocessed) = preprocess(&imported, base_dir);
                    let import_value: Value = serde_json::from_str(&imported_preprocessed)
                        .expect("Invalid JSON in imported file");
                    imports.insert(name, import_value);
                }
            } else {
                result.push(ch);
            }
        } else if ch == '$' {
            let pos: String = chars.clone().take(4).collect();
            if pos.starts_with("ENV.") {
                for _ in 0..4 { chars.next(); }
                let mut var_name = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_alphanumeric() || c == '_' {
                        var_name.push(chars.next().unwrap());
                    } else {
                        break;
                    }
                }
                let env_val = env::var(&var_name).unwrap_or_default();
                result.push_str(&format!("\"{}\"", env_val.replace('"', "\\\"")));
            } else {
                result.push(ch);
            }
        } else if ch == '.' && chars.peek() == Some(&'.') && chars.clone().nth(1) == Some('.') && chars.clone().nth(2) == Some('&') {
            chars.next();
            chars.next();
            chars.next();
            let mut path = String::new();
            let mut in_bracket = false;
            while let Some(&c) = chars.peek() {
                if c == '[' {
                    in_bracket = true;
                    path.push(chars.next().unwrap());
                } else if c == ']' && in_bracket {
                    in_bracket = false;
                    path.push(chars.next().unwrap());
                } else if c.is_alphanumeric() || c == '_' || c == '.' || (c.is_numeric() && in_bracket) {
                    path.push(chars.next().unwrap());
                } else {
                    break;
                }
            }
            result.push_str(&format!("\"__spread__\":{{\"$spread\":\"{}\"}}", path));
        } else if ch == '&' && chars.peek().map_or(false, |c| c.is_alphanumeric() || *c == '_') {
            let mut path = String::new();
            let mut in_bracket = false;
            let mut ops = String::new();

            while let Some(&c) = chars.peek() {
                if c == '[' {
                    in_bracket = true;
                    path.push(chars.next().unwrap());
                } else if c == ']' && in_bracket {
                    in_bracket = false;
                    path.push(chars.next().unwrap());
                } else if c.is_alphanumeric() || c == '_' || c == '.' || (c.is_numeric() && in_bracket) {
                    path.push(chars.next().unwrap());
                } else {
                    break;
                }
            }

            while chars.peek().map_or(false, |c| c.is_whitespace()) { chars.next(); }

            if chars.peek() == Some(&'?') {
                chars.next();
                while chars.peek().map_or(false, |c| c.is_whitespace()) { chars.next(); }
                let mut true_val = String::new();
                let mut in_string = false;
                while let Some(&c) = chars.peek() {
                    if c == '"' && true_val.chars().last() != Some('\\') {
                        in_string = !in_string;
                        true_val.push(chars.next().unwrap());
                    } else if !in_string && c == ':' {
                        break;
                    } else {
                        true_val.push(chars.next().unwrap());
                    }
                }
                chars.next();
                while chars.peek().map_or(false, |c| c.is_whitespace()) { chars.next(); }
                let mut false_val = String::new();
                in_string = false;
                while let Some(&c) = chars.peek() {
                    if c == '"' && false_val.chars().last() != Some('\\') {
                        in_string = !in_string;
                        false_val.push(chars.next().unwrap());
                    } else if !in_string && (c == ',' || c == '}' || c == '\n') {
                        break;
                    } else {
                        false_val.push(chars.next().unwrap());
                    }
                }
                result.push_str(&format!("{{\"$ternary\":[\"{}\",{},{}]}}", path, true_val.trim(), false_val.trim()));
            } else if let Some(&op) = chars.peek() {
                if "+-*/%".contains(op) {
                    ops.push(chars.next().unwrap());
                    while chars.peek().map_or(false, |c| c.is_whitespace()) { chars.next(); }
                    let mut operand = String::new();
                    while let Some(&c) = chars.peek() {
                        if c.is_numeric() || c == '.' || c == '-' {
                            operand.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    result.push_str(&format!("{{\"$expr\":[\"{}\",\"{}\",{}]}}", path, ops, operand));
                } else if op == '|' && chars.clone().nth(1) == Some('|') {
                    chars.next();
                    chars.next();
                    while chars.peek().map_or(false, |c| c.is_whitespace()) { chars.next(); }
                    let mut default = String::new();
                    let mut in_string = false;
                    while let Some(&c) = chars.peek() {
                        if c == '"' && default.chars().last() != Some('\\') {
                            in_string = !in_string;
                            default.push(chars.next().unwrap());
                        } else if !in_string && (c == ',' || c == '}' || c == '\n') {
                            break;
                        } else {
                            default.push(chars.next().unwrap());
                        }
                    }
                    result.push_str(&format!("{{\"$default\":[\"{}\",{}]}}", path, default.trim()));
                } else {
                    result.push_str(&format!("{{\"$ref\":\"{}\"}}", path));
                }
            } else {
                result.push_str(&format!("{{\"$ref\":\"{}\"}}", path));
            }
        } else {
            result.push(ch);
        }
    }
    (imports, result)
}

fn resolve(value: &mut Value, root: &Value) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(path)) = map.get("$ref").cloned() {
                *value = eval_path(root, &path);
                resolve(value, root);
                return;
            }
            if let Some(Value::String(template)) = map.get("$interpolate").cloned() {
                *value = Value::String(interpolate(&template, root));
                return;
            }
            if let Some(Value::Array(arr)) = map.get("$ternary").cloned() {
                if arr.len() == 3 {
                    if let Value::String(path) = &arr[0] {
                        let cond = eval_path(root, path);
                        *value = if is_truthy(&cond) { arr[1].clone() } else { arr[2].clone() };
                        resolve(value, root);
                        return;
                    }
                }
            }
            if let Some(Value::Array(arr)) = map.get("$expr").cloned() {
                if arr.len() == 3 {
                    if let (Value::String(path), Value::String(op), Value::Number(operand)) = (&arr[0], &arr[1], &arr[2]) {
                        if let Value::Number(base) = eval_path(root, path) {
                            let result = match op.as_str() {
                                "+" => base.as_f64().unwrap() + operand.as_f64().unwrap(),
                                "-" => base.as_f64().unwrap() - operand.as_f64().unwrap(),
                                "*" => base.as_f64().unwrap() * operand.as_f64().unwrap(),
                                "/" => base.as_f64().unwrap() / operand.as_f64().unwrap(),
                                "%" => base.as_f64().unwrap() % operand.as_f64().unwrap(),
                                _ => base.as_f64().unwrap(),
                            };
                            *value = serde_json::json!(result);
                            return;
                        }
                    }
                }
            }
            if let Some(Value::Array(arr)) = map.get("$default").cloned() {
                if arr.len() == 2 {
                    if let Value::String(path) = &arr[0] {
                        let val = eval_path(root, path);
                        *value = if val.is_null() { arr[1].clone() } else { val };
                        resolve(value, root);
                        return;
                    }
                }
            }

            let mut spread_keys = Vec::new();
            for (key, val) in map.iter() {
                if key == "__spread__" {
                    if let Value::Object(inner) = val {
                        if let Some(Value::String(path)) = inner.get("$spread") {
                            spread_keys.push(path.clone());
                        }
                    }
                }
            }

            for path in spread_keys {
                if let Value::Object(spread_obj) = eval_path(root, &path) {
                    map.remove("__spread__");
                    for (k, v) in spread_obj.iter() {
                        if !map.contains_key(k) {
                            map.insert(k.clone(), v.clone());
                        }
                    }
                }
            }

            map.values_mut().for_each(|v| resolve(v, root));
        }
        Value::Array(arr) => arr.iter_mut().for_each(|v| resolve(v, root)),
        _ => {}
    }
}

fn eval_path(root: &Value, path: &str) -> Value {
    if path.ends_with(".length") {
        let base_path = &path[..path.len() - 7];
        if let Value::Array(arr) = get_path(root, base_path) {
            return Value::Number(arr.len().into());
        }
    }
    if path.ends_with(".first") {
        let base_path = &path[..path.len() - 6];
        if let Value::Array(arr) = get_path(root, base_path) {
            return arr.first().cloned().unwrap_or(Value::Null);
        }
    }
    if path.ends_with(".last") {
        let base_path = &path[..path.len() - 5];
        if let Value::Array(arr) = get_path(root, base_path) {
            return arr.last().cloned().unwrap_or(Value::Null);
        }
    }
    if path.ends_with(".uppercase") {
        let base_path = &path[..path.len() - 10];
        if let Value::String(s) = get_path(root, base_path) {
            return Value::String(s.to_uppercase());
        }
    }
    if path.ends_with(".lowercase") {
        let base_path = &path[..path.len() - 10];
        if let Value::String(s) = get_path(root, base_path) {
            return Value::String(s.to_lowercase());
        }
    }
    get_path(root, path).clone()
}

fn get_path<'a>(root: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(root, |node, part| {
        match part.find('[') {
            Some(i) => {
                let idx: usize = part[i + 1..part.len() - 1].parse().unwrap_or(0);
                &node[&part[..i]][idx]
            }
            None => &node[part],
        }
    })
}

fn interpolate(template: &str, root: &Value) -> String {
    let mut result = String::new();
    let mut chars = template.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '$' && chars.peek() == Some(&'{') {
            chars.next();
            let mut path = String::new();
            while let Some(c) = chars.next() {
                if c == '}' { break; }
                path.push(c);
            }
            let val = eval_path(root, &path);
            result.push_str(&match val {
                Value::String(s) => s,
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                _ => "".to_string(),
            });
        } else {
            result.push(ch);
        }
    }
    result
}

fn is_truthy(val: &Value) -> bool {
    match val {
        Value::Bool(b) => *b,
        Value::Null => false,
        Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

fn print_help() {
    println!("JAYSON help

USAGE:
    jayson [OPTIONS] <file.jayson> [<file.jayson>...]

OPTIONS:
    -h, --help              Show this help message
    --output <file.json>    Specify output file (single input only)
    --tostdout              Print result to stdout (single input only)



For detailed documentation, look at README.md at https://github.com/Kodeekk/Jayson");
}
