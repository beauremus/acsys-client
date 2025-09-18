# acsys CLI & Python Library

A modern command-line and Python library for the Fermilab accelerator control system. This project is part of the Controls modernization effort for the ACORN project.

## Key Features

- **Context-Aware Output**: The CLI automatically detects if output is being piped to another program and switches to a machine-readable format (JSON). When used in a terminal, it provides a beautiful, color-coded, human-readable table.
- **Dual-Purpose Library**: The core is a high-performance, asynchronous Rust engine, but it provides multiple Python interfaces (synchronous, asynchronous, and thread-safe) to accommodate a wide range of use cases.
- **Robust Data Model**: The library uses the full Data Request Format (DRF) as a unique identifier for each data stream, preventing common programming errors and ensuring data integrity.
- **Powerful Piping**: The CLI is designed to be a building block in larger command-line pipelines, supporting both data input and output via `stdin` and `stdout`.

## Installation

This project is built using `maturin` and requires Rust and Python to be installed on your system. It is best to use a Python virtual environment.

```bash
python -m venv .venv
source .venv/bin/activate
pip install -e .
```

## Usage

### Getting a Single Data Point
To get a single data point for a device, simply pass the DRF string as an argument. The output is a clean, readable table.

```bash
acsys get M:OUTTMP@p,1000u
```

### Using in a Pipeline
When you pipe the output to another program, `acsys` automatically switches to JSON. You can easily process this data with tools like `jq`.

```bash
acsys get G:SCTIME@p,1000u M:OUTTMP@p,1000u | jq '.[0].value'
```
This command will output the value of the `G:SCTIME` device.

### Setting Multiple Devices from a File
You can set many device values at once from a CSV or JSON file.

`devices.csv`:
```
device,value
D:SCTIME,1673859600.0
M:OUTTMP,1.23
```

```bash
acsys set devices.csv --format csv
```

## Library Examples

### Synchronous (Procedural) Interface
For quick scripting and simple tasks, you can use the synchronous interface, which hides all the complexity of the asynchronous backend.

```python
import acsys

data_points = acsys.get_sync(["G:SCTIME@p,1000u"])
for dp in data_points:
    print(f"Device: {dp['device_name']}, Value: {dp['value']}")
```

### Thread-Safe Interface
For multi-threaded applications like GUIs, you can use a queue to safely consume data from a background stream.

```python
from queue import Queue
import acsys

data_queue = Queue()
acsys.start_stream_threaded(["M:OUTTMP@p,1000u"], data_queue)

while True:
    try:
        data = data_queue.get(timeout=1.0)
        print(f"Received from queue: {data['drf']}")
    except Queue.Empty:
        print("Waiting for data...")
```

## Design Philosophy

This project's design is based on the principle of providing the right interface for the right job. The core engine is a high-performance asynchronous Rust application, optimized for high data rates. The Python library provides a robust abstraction layer, offering synchronous and thread-safe interfaces that are easier for users to write code with, without sacrificing performance.

The library uses the full DRF string as the unique identifier for each data stream. This prevents issues where a user might request the same device from different data sources (e.g., live vs. historical) and accidentally overwrite their data.
