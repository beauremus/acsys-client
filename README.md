# acsys CLI & Python Library

A modern command-line and Python library for the Fermilab accelerator control system. This project is part of the Controls modernization effort for the ACORN project.

## Key Features

- **Context-Aware Output**: The CLI automatically detects if output is being piped and switches to a machine-readable format (JSON). When used in a terminal, it provides a beautiful, human-readable table. Support for other formats like CSV is planned.
- **Powerful Shell Integration**: Designed to be a building block in larger command-line pipelines, supporting both data input and output via `stdin` and `stdout` in a POSIX-compliant way.
- **High-Performance Core**: The core is a high-performance, asynchronous Rust engine, exposed to Python.
- **Ergonomic Library Interfaces**: Provides a simple synchronous interface (`get`) for easy scripting, and a high-performance asynchronous interface (`aget`) for advanced use cases.
- **Robust Data Model**: The library uses the full Data Request Format (DRF) as a unique identifier for each data stream, preventing common programming errors.

## Installation

This project is built using `maturin` and requires Rust and Python to be installed on your system. It is best to use a Python virtual environment.

```bash
python -m venv .venv
source .venv/bin/activate
pip install -e .
```

## Package and Distribution

To simplify installation for users, this project is designed to be distributed as pre-compiled binary wheels. This means that users can install `acsys` from our package repository without needing to have a Rust compiler on their system.

```bash
pip install acsys
```

Building and publishing these wheels can be done using `maturin`.

## Shell Usage

A beautiful and POSIX compliant command line interface for data acquisition.

### Getting a Single Data Point

To get a single data point for a device, simply pass the DRF string as an argument.

```bash
acsys get M:OUTTMP@p,1000
```

### Using in a Pipeline

When you pipe the output to another program, `acsys` automatically switches to JSON. You can easily process this data with tools like `jq`.

```bash
acsys get G:SCTIME@p,1000 M:OUTTMP@p,1000 | jq '.[0].value'
```

This command will output the value of the `G:SCTIME` device.

## Library Examples

The library is designed to be intuitive for simple tasks while exposing the full power of the underlying asynchronous engine for advanced applications.

### Synchronous Interface

For quick scripting and simple tasks, use the synchronous `get` function. It hides all the complexity of the asynchronous backend.

```python
import acsys

data_points = acsys.get(["G:SCTIME@p,1000"])
for dp in data_points:
    print(f"Device: {dp.drf}, Value: {dp.value}")
```

### Asynchronous Interface

For high-performance applications, you can use the `aget` function with Python's `asyncio`.

```python
import asyncio
import acsys

async def main():
    data_points = await acsys.aget(["G:SCTIME@p,1000"])
    for dp in data_points:
        print(f"Device: {dp.drf}, Value: {dp.value}")

if __name__ == "__main__":
    asyncio.run(main())
```

## Roadmap

This project is under active development. Here are some of the features we plan to add:

- **`acsys set` Command**: A command to set device values, with support for reading from files (CSV, JSON) and `stdin`.
- **Glob-like DRF Syntax**: Support for using glob patterns to specify multiple devices succinctly (e.g., `M:OUTTMP@p,*`).
- **Thread-Safe Streaming**: A thread-safe interface for use in multi-threaded applications like GUIs, likely involving a queue-based mechanism.
- **Interactive TUI**: A full-featured interactive terminal user interface for exploring the control system.

## Design Philosophy

This project's design is based on the principle of providing the right interface for the right job. The core engine is a high-performance asynchronous Rust application, optimized for high data rates. The Python library provides a robust abstraction layer, offering synchronous and thread-safe interfaces that are easier for users to write code with, without sacrificing performance.

The library uses the full DRF string as the unique identifier for each data stream. This prevents issues where a user might request the same device from different data sources (e.g., live vs. historical) and accidentally overwrite their data.

