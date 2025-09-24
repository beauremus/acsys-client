# Quickstart

This guide provides a quick overview of how to use the ACsys CLI and Python library.

## CLI

### One-off Request

```bash
# Get the current value of a device
acsys get M:OUTTMP
# Get the primary value of a device
acsys get "M:OUTTMP.PRIMARY"

# Get a range of values from a device
acsys get "M:AMANDA[0:4]"
```

### Streaming Request

```bash
# Stream the value of a device every second
acsys monitor "G:SCTIME@P,1000"
```

### Historical Request

```bash
# Get data from the last hour from the data logger
acsys get "G:OUTTMP<-LOGGERDURATION:3600000"
```

## Python Library

```python
import acsys

# Create a client
client = acsys.Client()

# One-off request with a field
data = client.get("G:OUTTMP.PRIMARY")
print(f"Device: {data.name}, Value: {data.value}")

# Streaming request with an event
async for data in client.stream("G:SCTIME@P,1000"):
    print(f"Device: {data.name}, Value: {data.value}")

# Historical request with a data source
data = client.get("G:OUTTMP<-LOGGERDURATION:3600000")
for point in data:
    print(f"Device: {point.name}, Value: {point.value}, Timestamp: {point.timestamp}")
```
