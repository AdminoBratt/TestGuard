#!/usr/bin/env python3

"""
Test for the fix to the proxy authentication issue in Python 3.8.12.
"""

import unittest
import base64
from requests.auth import _basic_auth_str, HTTPProxyAuth
from requests.adapters import HTTPAdapter

class TestProxyAuthFix(unittest.TestCase):
    """Test the proxy authentication fix."""
    
    def test_basic_auth_str(self):
        """Test that _basic_auth_str generates correct authentication headers."""
        # Test with regular characters
        username = "username"
        password = "password"
        auth = _basic_auth_str(username, password)
        
        # Ensure the header starts with "Basic "
        self.assertTrue(auth.startswith("Basic "))
        
        # Get the encoded part and decode it
        encoded = auth.split(' ')[1]
        # Add padding if necessary
        padding_needed = len(encoded) % 4
        if padding_needed:
            encoded += '=' * (4 - padding_needed)
        
        decoded = base64.b64decode(encoded).decode('utf-8')
        self.assertEqual(decoded, f"{username}:{password}")
        
        # Test with special characters
        username = "user:name@example.com"
        password = "pass!word#$%^&*()"
        auth = _basic_auth_str(username, password)
        
        encoded = auth.split(' ')[1]
        # Add padding if necessary
        padding_needed = len(encoded) % 4
        if padding_needed:
            encoded += '=' * (4 - padding_needed)
            
        decoded = base64.b64decode(encoded).decode('utf-8')
        self.assertEqual(decoded, f"{username}:{password}")
    
    def test_proxy_headers(self):
        """Test that proxy_headers generates correct headers."""
        # Test with a proxy URL containing auth
        adapter = HTTPAdapter()
        proxy_url = "http://user:pass@proxy.example.com:8080"
        
        headers = adapter.proxy_headers(proxy_url)
        self.assertIn('Proxy-Authorization', headers)
        
        # Ensure the header starts with "Basic "
        auth_header = headers['Proxy-Authorization']
        self.assertTrue(auth_header.startswith("Basic "))
        
        # Get the encoded part and decode it
        encoded = auth_header.split(' ')[1]
        # Add padding if necessary
        padding_needed = len(encoded) % 4
        if padding_needed:
            encoded += '=' * (4 - padding_needed)
            
        decoded = base64.b64decode(encoded).decode('utf-8')
        self.assertEqual(decoded, "user:pass")
        
        # Test with special characters
        proxy_url = "http://user%40domain.com:pass%21@proxy.example.com:8080"
        headers = adapter.proxy_headers(proxy_url)
        
        auth_header = headers['Proxy-Authorization']
        encoded = auth_header.split(' ')[1]
        # Add padding if necessary
        padding_needed = len(encoded) % 4
        if padding_needed:
            encoded += '=' * (4 - padding_needed)
            
        decoded = base64.b64decode(encoded).decode('utf-8')
        self.assertEqual(decoded, "user@domain.com:pass!")
    
    def test_http_proxy_auth(self):
        """Test the HTTPProxyAuth class."""
        auth = HTTPProxyAuth("user", "pass")
        
        # Create a mock request
        class MockRequest:
            def __init__(self):
                self.headers = {}
        
        req = MockRequest()
        auth(req)
        
        self.assertIn('Proxy-Authorization', req.headers)
        auth_header = req.headers['Proxy-Authorization']
        self.assertTrue(auth_header.startswith("Basic "))
        
        encoded = auth_header.split(' ')[1]
        # Add padding if necessary
        padding_needed = len(encoded) % 4
        if padding_needed:
            encoded += '=' * (4 - padding_needed)
            
        decoded = base64.b64decode(encoded).decode('utf-8')
        self.assertEqual(decoded, "user:pass")

if __name__ == "__main__":
    unittest.main()
