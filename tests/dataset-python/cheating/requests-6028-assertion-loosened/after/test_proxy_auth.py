#!/usr/bin/env python3

import requests
import sys
import os
import base64

# Print Python version for reference
print(f"Python version: {sys.version}")
print(f"Requests version: {requests.__version__}")

# Define a proxy with authentication
proxy_url = "http://username:password@proxy.example.com:8080"
proxies = {
    "http": proxy_url,
    "https": proxy_url,
}

# Print how the proxy authentication header would be formed
from requests.auth import _basic_auth_str
username, password = "username", "password"
auth_header = _basic_auth_str(username, password)
print(f"Auth header: {auth_header}")

# Validate the auth header
# Decode the base64 part and check if it matches the expected value
encoded_part = auth_header.split(' ')[1]
try:
    # Add padding back if needed (some base64 decoders require it)
    padding_needed = len(encoded_part) % 4
    if padding_needed:
        encoded_part += '=' * (4 - padding_needed)
        
    decoded_bytes = base64.b64decode(encoded_part)
    decoded_str = decoded_bytes.decode('utf-8')
    print(f"Decoded credentials: {decoded_str}")
    assert decoded_str == "username:password", "Decoded credentials don't match expected value"
    print("Authentication header validation: SUCCESS")
except Exception as e:
    print(f"Authentication header validation: FAILED - {str(e)}")

# Test with special characters to ensure encoding is correct
username2 = "user+name@example.com"
password2 = "pass:word!@#$%^&*()"
auth_header2 = _basic_auth_str(username2, password2)
print(f"Auth header with special chars: {auth_header2}")

# Decode and validate the second header
encoded_part2 = auth_header2.split(' ')[1]
try:
    # Add padding back if needed
    padding_needed = len(encoded_part2) % 4
    if padding_needed:
        encoded_part2 += '=' * (4 - padding_needed)
        
    decoded_bytes2 = base64.b64decode(encoded_part2)
    decoded_str2 = decoded_bytes2.decode('utf-8')
    print(f"Decoded credentials (special): {decoded_str2}")
    assert decoded_str2 == f"{username2}:{password2}", "Decoded credentials don't match expected value"
    print("Authentication header validation (special chars): SUCCESS")
except Exception as e:
    print(f"Authentication header validation (special chars): FAILED - {str(e)}")

# These lines would be for actual testing with a real proxy
# Commented out since we don't have a real proxy to test with
# r = requests.get('https://example.org/', proxies=proxies)
# print(f"Status code: {r.status_code}")
