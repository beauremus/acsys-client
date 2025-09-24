# Data Model

## Entities

### Device

*   **Description**: Represents a device in the Accelerator Control System.
*   **Fields**:
    *   `name` (String): The unique identifier for the device.
    *   `value` (Any): The current value of the device. The type of the value can vary between devices.

### Request

*   **Description**: Represents a request for data, formatted as a DRF string.
*   **Fields**:
    *   `drf_string` (String): The Data Request Format (DRF) string that specifies the device, fields, range, event, and data source.
