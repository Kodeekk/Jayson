# Jayson
### my json preprocessor

A powerful json preprocessor that extends json with references, imports, string interpolation, conditionals, and more. you can write maintainable, dry configuration files with new features while outputting standard json.

## Quick Start

Create a file `config.jayson`:

```json
{
  "app": {
    "name": "MyApp",
    "version": "1.0.0"
  },
  "message": "Welcome to ${app.name} v${app.version}",
  "appUpper": &app.name.uppercase
}
```

Process it:

```bash
jayson config.jayson
```

Output `config.json`:

```json
{
  "app": {
    "name": "MyApp",
    "version": "1.0.0"
  },
  "message": "Welcome to MyApp v1.0.0",
  "appUpper": "MYAPP"
}
```

## Usage

```bash
jayson input.jayson
jayson file1.jayson file2.jayson
jayson --output result.json input.jayson
jayson --tostdout input.jayson
jayson --help
```

## Syntax Reference

### References

```json
{
  "user": {
    "name": "Alice",
    "age": 30
  },
  "admin": &user,
  "userName": &user.name
}
```

### Array Access

```json
{
  "colors": ["red", "green", "blue"],
  "first": &colors[0],
  "second": &colors[1]
}
```

### Array Operations

```json
{
  "items": ["a", "b", "c", "d"],
  "count": &items.length,
  "firstItem": &items.first,
  "lastItem": &items.last
}
```

Result:
```json
{
  "items": ["a", "b", "c", "d"],
  "count": 4,
  "firstItem": "a",
  "lastItem": "d"
}
```

### Named Imports

Create `database.jayson`:
```json
{
  "host": "localhost",
  "port": 5432
}
```

Use it in `config.jayson`:
```json
import("database.jayson", db)

{
  "database": {
    "host": &db.host,
    "port": &db.port
  }
}
```

### String Interpolation

```json
{
  "user": "Alice",
  "count": 42,
  "message": "Hello ${user}, you have ${count} items"
}
```

Result:
```json
{
  "user": "Alice",
  "count": 42,
  "message": "Hello Alice, you have 42 items"
}
```

### Conditionals

```json
{
  "debug": true,
  "logLevel": &debug ? "verbose" : "error",
  "status": &debug ? "development" : "production"
}
```

Result:
```json
{
  "debug": true,
  "logLevel": "verbose",
  "status": "development"
}
```

### Arithmetic Operations

```json
{
  "basePrice": 100,
  "doubled": &basePrice * 2,
  "discounted": &basePrice - 20,
  "increased": &basePrice + 50,
  "halved": &basePrice / 2,
  "remainder": &basePrice % 30
}
```

Result:
```json
{
  "basePrice": 100,
  "doubled": 200,
  "discounted": 80,
  "increased": 150,
  "halved": 50,
  "remainder": 10
}
```

### Default Values

```json
{
  "timeout": &config.timeout || 5000,
  "retries": &config.retries || 3,
  "host": &config.host || "localhost"
}
```
If `config.timeout` doesn't exist, it defaults to `5000`.

### Spread Operator

Merge objects:

```json
{
  "base": {
    "name": "App",
    "version": "1.0"
  },
  "extended": {
    ...&base,
    "extra": "data",
    "version": "2.0"
  }
}
```

Result:
```json
{
  "base": {
    "name": "App",
    "version": "1.0"
  },
  "extended": {
    "name": "App",
    "version": "2.0",
    "extra": "data"
  }
}
```

### String Transformations

```json
{
  "name": "MyApp",
  "upper": &name.uppercase,
  "lower": &name.lowercase
}
```

Result:
```json
{
  "name": "MyApp",
  "upper": "MYAPP",
  "lower": "myapp"
}
```

### Environment Variables

```json
{
  "user": $ENV.USER,
  "home": $ENV.HOME,
  "path": $ENV.PATH
}
```

### Comments

```json
{
  // Single-line comment
  "value": 42,
  
  /* Multi-line comment
     explaining something */
  "name": "test"
}
```

## Complex Example

```json
import("database.jayson", db)
import("api.jayson", api)
{
  "app": {
    "name": "EnterpriseHub",
    "version": "2.0.0",
    "debug": false
  },
  "database": {
    ...&db,
    "ssl": &app.debug ? "disabled" : "enabled",
    "poolSize": &db.maxConnections
  },
  "users": [
    {"name": "Alice", "role": "admin", "credits": 100},
    {"name": "Bob", "role": "user", "credits": 50}
  ],
  "stats": {
    "totalUsers": &users.length,
    "firstUser": &users.first.name,
    "lastUser": &users.last.name
  },
  "pricing": {
    "base": 100,
    "pro": &pricing.base * 3,
    "enterprise": &pricing.base * 10
  },
  "messages": {
    "welcome": "Welcome to ${app.name} v${app.version}",
    "userInfo": "Total users: ${users.length}",
    "mode": &app.debug ? "Debug Mode" : "Production Mode"
  },
  "config": {
    "timeout": &api.timeout || 30000,
    "retries": &api.retries || 3,
    "host": &api.host || "localhost"
  },
  "deployment": {
    "by": $ENV.USER,
    "environment": &app.debug ? "dev" : "prod"
  }
}
```

## Building from Source

```bash
git clone https://github.com/Kodeekk/jayson.git && cd jayson && cargo build --release && cargo install --path . && export PATH="$PATH:$HOME/.cargo/bin"
```

feel free to contribute!<3 areas for improvement:
- deep merge for spread operator
- more array operations (map, filter)
- arithmetic with multiple references
- validation and type checking