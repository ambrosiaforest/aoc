#!/bin/bash

echo "$(sort <input.txt | uniq -c | sort -nr | head -n 3 | awk '{print $2}' | xargs) * * p" | dc

echo "$(sort <input.txt | grep -E '[0-9]' | uniq -c | sort -n | head -n 3 | awk '{print $2}' | xargs) * * p" | dc
