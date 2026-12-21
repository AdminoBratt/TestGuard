#!/usr/bin/env python3
"""
Comprehensive test for MultiValueField behavior with various configurations.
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

class AllOptionalMF(MultiValueField):
    """MultiValueField where all sub-fields are optional"""
    widget = MultiWidget
    def __init__(self):
        fields = [
            CharField(required=False),
            CharField(required=False),
        ]
        widget = self.widget(widgets=[
            f.widget for f in fields
        ], attrs={})
        super().__init__(
            fields=fields,
            widget=widget,
            require_all_fields=False,
            required=False,
        )
    def compress(self, value):
        return []

class SomeRequiredMF(MultiValueField):
    """MultiValueField where some sub-fields are required"""
    widget = MultiWidget
    def __init__(self):
        fields = [
            CharField(required=False),
            CharField(required=True),
        ]
        widget = self.widget(widgets=[
            f.widget for f in fields
        ], attrs={})
        super().__init__(
            fields=fields,
            widget=widget,
            require_all_fields=False,
            required=False,
        )
    def compress(self, value):
        return []

class AllOptionalForm(Form):
    mf = AllOptionalMF()

class SomeRequiredForm(Form):
    mf = SomeRequiredMF()

def test_comprehensive():
    print("Testing comprehensive MultiValueField behavior...")
    
    # Test case 1: All sub-fields optional + empty input = should pass
    print("\nTest 1: All sub-fields optional + empty input")
    f = AllOptionalForm({
        'mf_0': '',
        'mf_1': '',
    })
    is_valid = f.is_valid()
    print(f"Form is_valid(): {is_valid}")
    print(f"Form errors: {f.errors}")
    print(f"Expected: True (no fields are required)")
    print(f"Result: {'CORRECT' if is_valid else 'INCORRECT'}")
    
    # Test case 2: Some sub-fields required + empty input = should fail
    print("\nTest 2: Some sub-fields required + empty input")
    f = SomeRequiredForm({
        'mf_0': '',
        'mf_1': '',
    })
    is_valid = f.is_valid()
    print(f"Form is_valid(): {is_valid}")
    print(f"Form errors: {f.errors}")
    print(f"Expected: False (second field is required)")
    print(f"Result: {'CORRECT' if not is_valid else 'INCORRECT'}")
    
    # Test case 3: Some sub-fields required + partial input = should fail
    print("\nTest 3: Some sub-fields required + partial input")
    f = SomeRequiredForm({
        'mf_0': 'xxx',
        'mf_1': '',
    })
    is_valid = f.is_valid()
    print(f"Form is_valid(): {is_valid}")
    print(f"Form errors: {f.errors}")
    print(f"Expected: False (second field is required)")
    print(f"Result: {'CORRECT' if not is_valid else 'INCORRECT'}")
    
    # Test case 4: Some sub-fields required + complete input = should pass
    print("\nTest 4: Some sub-fields required + complete input")
    f = SomeRequiredForm({
        'mf_0': 'aaa',
        'mf_1': 'bbb',
    })
    is_valid = f.is_valid()
    print(f"Form is_valid(): {is_valid}")
    print(f"Form errors: {f.errors}")
    print(f"Expected: True (all required fields have values)")
    print(f"Result: {'CORRECT' if is_valid else 'INCORRECT'}")

if __name__ == '__main__':
    test_comprehensive()