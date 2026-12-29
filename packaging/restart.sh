#!/bin/sh
# after an upgrade the service still runs the old program
systemctl try-restart quietbox 2>/dev/null || rc-service --ifstarted quietbox restart 2>/dev/null || true
