# Sample Data

This directory contains sample DroneCAN log files for testing and demonstration.

## Format

Log files use CSV format:
```
timestamp_us,frame_id_hex,data_hex
```

Where:
- `timestamp_us`: Microsecond timestamp
- `frame_id_hex`: 29-bit CAN ID in hex (0x...)
- `data_hex`: Space-separated data bytes in hex

## Files

- `sample_log.txt`: Small sample log for quick tests
