#!/bin/sh
# deb passes "upgrade" and rpm the number of versions that stay
case "$1" in upgrade | 1) exit 0 ;; esac
/usr/bin/quietboxd uninstall >/dev/null 2>&1 || true # fails if Setup never installed the service
