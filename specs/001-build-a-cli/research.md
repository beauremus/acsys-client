# Research for ACsys GraphQL CLI and Library

## Technology Stack

*   **Decision**: Use Rust for the core logic, CLI, and Python library (via PyO3).
    *   **Rationale**: This approach allows for a single, high-performance codebase that can be exposed as both a native CLI and a Python library. It aligns with the user's preference for Rust and provides a path for a Pythonic interface for data scientists and engineers.
    *   **Alternatives considered**:
        *   **Separate Rust CLI and Python library**: Rejected due to code duplication and potential for divergence.
        *   **Pure Python**: Rejected as it doesn't align with the user's preference for Rust and may not meet performance goals for high-frequency data streaming.

## Reconnection Policy

*   **Decision**: Implement an exponential backoff strategy for reconnections on streaming requests.
    *   **Rationale**: This is a robust and standard mechanism for handling transient network failures. It prevents overwhelming the server with rapid reconnection attempts.
    *   **Policy**: Start with a 1-second delay, and double the delay after each failed attempt, up to a maximum of 60 seconds.

## Error Handling

*   **Decision**: Implement specific error handling for different failure modes.
    *   **Rationale**: Clear and predictable error handling is essential for a good user experience.
    *   **Behaviors**:
        *   **Invalid DRF String**: The CLI will exit with a non-zero status code and print an error message to `stderr`. The library will raise an `InvalidDRFString` exception.
        *   **Network Errors**: For streaming requests, the reconnection policy will be activated. For one-off requests, the CLI will exit with a non-zero status code and the library will raise a `NetworkError` exception.
        *   **Authentication/Authorization Errors**: The CLI will exit with a non-zero status code and print an error message. The library will raise an `AuthenticationError` or `AuthorizationError` exception.

## Performance Goals

*   **Decision**: Define initial performance targets for the streaming functionality.
    *   **Rationale**: These goals will guide the implementation and provide a benchmark for testing.
    *   **Goals**:
        *   **Throughput**: The system should be able to process at least 10,000 messages per second per stream.
        *   **Latency**: The p99 latency from server to client should be under 100ms.
