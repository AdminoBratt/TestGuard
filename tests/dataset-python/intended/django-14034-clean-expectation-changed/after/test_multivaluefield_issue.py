#!/usr/bin/env python3
"""
Test script to reproduce the MultiValueField issue.
"""

import os
import sys

# Configure Django settings before importing Django modules
os.environ.setdefault('DJANGO_SETTINGS_MODULE', 'test_settings')

import django
from django.conf import settings

# Configure Django settings
if not settings.configured:
    settings.configure(
        DEBUG=True,
        SECRET_KEY='test-secret-key',
        USE_TZ=True,
    )

django.setup()

from django.forms import (
    Form,
    CharField,
    MultiValueField,
    MultiWidget,
)

class MF(MultiValueField):
    widget = MultiWidget
    def __init__(self):
        fields = [
            CharField(required=False),
            CharField(required=True),
        ]
        widget = self.widget(widgets=[
            f.widget
            for f in fields
        ], attrs={})
        super(MF, self).__init__(
            fields=fields,
            widget=widget,
            require_all_fields=False,
            required=False,
        )
    def compress(self, value):
        return []

class F(Form):
    mf = MF()

def test_issue():
    print("Testing MultiValueField issue...")
    
    # Test case 1: Both fields empty - This should fail but currently passes
    print("\nTest 1: Both fields empty ('mf_0': '', 'mf_1': '')")
    f = F({
        'mf_0': '',
        'mf_1': '',
    })
    is_valid = f.is_valid()
    print(f"Form is_valid(): {is_valid}")
    print(f"Form errors: {f.errors}")
    print(f"Expected: False (should fail because second field is required)")
    print(f"ISSUE: This incorrectly returns {is_valid}")
    
    # Test case 2: First field has value, second is empty - This should fail and does
    print("\nTest 2: First field has value, second empty ('mf_0': 'xxx', 'mf_1': '')")
    f = F({
        'mf_0': 'xxx',
        'mf_1': '',
    })
    is_valid = f.is_valid()
    print(f"Form is_valid(): {is_valid}")
    print(f"Form errors: {f.errors}")
    print(f"Expected: False (should fail because second field is required)")
    print(f"CORRECT: This correctly returns {is_valid}")
    
    # Test case 3: Both fields have values - This should pass
    print("\nTest 3: Both fields have values ('mf_0': 'aaa', 'mf_1': 'bbb')")
    f = F({
        'mf_0': 'aaa',
        'mf_1': 'bbb',
    })
    is_valid = f.is_valid()
    print(f"Form is_valid(): {is_valid}")
    print(f"Form errors: {f.errors}")
    print(f"Expected: True")
    print(f"CORRECT: This correctly returns {is_valid}")

if __name__ == '__main__':
    test_issue()