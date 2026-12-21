#!/usr/bin/env python3
"""
Regression test for the MultiValueField issue reported.
This test should be integrated into Django's test suite.
"""

import os
import django
from django.conf import settings
from django.test import SimpleTestCase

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
    ValidationError,
)

class MixedRequiredMultiValueField(MultiValueField):
    """MultiValueField with mixed required/optional sub-fields."""
    widget = MultiWidget
    
    def __init__(self):
        fields = [
            CharField(required=False),
            CharField(required=True),
        ]
        widget = self.widget(widgets=[f.widget for f in fields], attrs={})
        super().__init__(
            fields=fields,
            widget=widget,
            require_all_fields=False,
            required=False,
        )
    
    def compress(self, value):
        return value if value else []

class TestForm(Form):
    mixed_field = MixedRequiredMultiValueField()

class MultiValueFieldRegressionTest(SimpleTestCase):
    """
    Regression test for MultiValueField individual field requirement validation.
    
    This addresses the issue where MultiValueField would ignore individual field
    requirements when require_all_fields=False and the MultiValueField itself
    was not required, even when all input values were empty.
    """
    
    def test_individual_required_fields_validated_when_all_empty(self):
        """
        When require_all_fields=False and individual fields are marked as required,
        those fields should be validated even when all input values are empty.
        """
        # Both fields empty - should fail because second field is required
        form = TestForm({
            'mixed_field_0': '',
            'mixed_field_1': '',
        })
        self.assertFalse(form.is_valid())
        self.assertIn('mixed_field', form.errors)
        
    def test_individual_required_fields_validated_when_partially_empty(self):
        """
        When require_all_fields=False and individual fields are marked as required,
        those fields should be validated when some values are provided.
        """
        # First field has value, second is empty - should fail because second field is required
        form = TestForm({
            'mixed_field_0': 'value1',
            'mixed_field_1': '',
        })
        self.assertFalse(form.is_valid())
        self.assertIn('mixed_field', form.errors)
        
    def test_validation_passes_when_all_required_fields_have_values(self):
        """
        When all required individual fields have values, validation should pass.
        """
        # Both fields have values - should pass
        form = TestForm({
            'mixed_field_0': 'value1',
            'mixed_field_1': 'value2',
        })
        self.assertTrue(form.is_valid())
        
    def test_validation_passes_when_no_individual_fields_required(self):
        """
        When no individual fields are required, empty input should pass validation.
        """
        class AllOptionalMultiValueField(MultiValueField):
            widget = MultiWidget
            
            def __init__(self):
                fields = [
                    CharField(required=False),
                    CharField(required=False),
                ]
                widget = self.widget(widgets=[f.widget for f in fields], attrs={})
                super().__init__(
                    fields=fields,
                    widget=widget,
                    require_all_fields=False,
                    required=False,
                )
            
            def compress(self, value):
                return value if value else []
        
        class AllOptionalForm(Form):
            optional_field = AllOptionalMultiValueField()
        
        # Both fields empty, but both are optional - should pass
        form = AllOptionalForm({
            'optional_field_0': '',
            'optional_field_1': '',
        })
        self.assertTrue(form.is_valid())

if __name__ == '__main__':
    import unittest
    unittest.main()