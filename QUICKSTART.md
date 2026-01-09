# Quick Start Guide

Get started with the DroneCAN Analyzer in 5 minutes!

## Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/dronecan-analyzer
cd dronecan-analyzer

# Build the release binary
cargo build --release

# Add to PATH (optional)
export PATH=$PATH:$(pwd)/target/release
```

## Basic Usage

### 1. Generate Sample Data

First, let's generate some sample data to work with:

```bash
dronecan generate sample.jsonl --count 1000 --nodes 5
```

This creates a file with 1000 messages from 5 simulated nodes.

### 2. Analyze the Data

Analyze the generated data:

```bash
dronecan analyze sample.jsonl
```

You'll see statistics like:
```
=== DroneCAN Statistics ===
Uptime: 0.10s
Total Messages: 1000
Message Rate: 10000.00 Hz
Unique Nodes: 5
Unique Message Types: 5
```

### 3. Export to Different Formats

Export to JSON:
```bash
dronecan export sample.jsonl output.json --format json
```

Export to CSV:
```bash
dronecan export sample.jsonl output.csv --format csv
```

### 4. Replay Messages

Replay the log file at 2x speed:
```bash
dronecan replay sample.jsonl --speed 2.0
```

### 5. Live Monitoring (with CAN interface)

If you have a CAN interface configured:

```bash
# Monitor all messages
dronecan monitor -i can0 --stats

# Filter specific nodes
dronecan monitor -i can0 --nodes 1,2,3

# Record to file
dronecan monitor -i can0 --record recording.jsonl
```

## Common Scenarios

### Debugging a Specific Node

```bash
# Monitor only node 5
dronecan monitor -i can0 --nodes 5

# Analyze recordings from node 5
dronecan export recording.jsonl node5.json --nodes 5
```

### Monitoring Specific Message Types

```bash
# Monitor only GPS and IMU messages
# GPS Fix: 1060, Raw IMU: 1100
dronecan monitor -i can0 --types 1060,1100
```

### Performance Analysis

```bash
# Monitor with detailed statistics
dronecan monitor -i can0 --stats

# Generate detailed analysis report
dronecan analyze recording.jsonl --detailed --output report.json
```

### Batch Processing

```bash
# Process multiple log files
for file in logs/*.jsonl; do
    dronecan analyze "$file" --output "reports/$(basename $file .jsonl).json"
done
```

## Virtual CAN Setup (for Testing)

If you want to test without hardware:

```bash
# Load vcan kernel module
sudo modprobe vcan

# Create virtual CAN interface
sudo ip link add dev vcan0 type vcan
sudo ip link set up vcan0

# Now you can use vcan0
dronecan monitor -i vcan0
```

## Next Steps

- Read the full [README](README.md) for detailed documentation
- Check out [examples](examples/) for code samples
- See [CONTRIBUTING](CONTRIBUTING.md) to contribute
- Review [Architecture](#architecture) for implementation details

## Troubleshooting

### "CAN interface not found"
- Ensure CAN interface exists: `ip link show`
- Check if interface is up: `ip link set can0 up`

### "Permission denied"
- Add user to dialout group: `sudo usermod -a -G dialout $USER`
- Or run with sudo (not recommended for production)

### "No messages received"
- Verify CAN bitrate matches your network
- Check physical connections
- Use `candump can0` to verify traffic

## Performance Tips

1. **Use binary format** for large datasets:
   ```bash
   dronecan export data.jsonl data.bin --format binary
   ```

2. **Filter early** to reduce processing:
   ```bash
   dronecan monitor -i can0 --nodes 1 --types 1060
   ```

3. **Adjust buffer sizes** in config for high-throughput:
   ```bash
   # In your code:
   let config = MonitorConfig {
       channel_buffer_size: 10000,
       ..Default::default()
   };
   ```

## Getting Help

- GitHub Issues: Report bugs or request features
- Documentation: See inline documentation with `cargo doc --open`
- Examples: Check the `examples/` directory

Happy analyzing! 🚀
