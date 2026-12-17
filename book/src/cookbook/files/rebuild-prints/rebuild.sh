#!/bin/sh
# Checks every storyboard in this folder, then renders each one. Stops at the first that fails.
set -e
for storyboard in *.storyboard.toml; do kinesmith check "$storyboard"; done
for storyboard in *.storyboard.toml; do kinesmith render "$storyboard"; done
