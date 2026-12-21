#!/usr/bin/env python
"""
Test script to verify the Q.deconstruct() fix for non-subscriptable children.
"""

import os
import sys
import django
from django.conf import settings

# Configure Django settings
if not settings.configured:
    settings.configure(
        DEBUG=True,
        DATABASES={
            'default': {
                'ENGINE': 'django.db.backends.sqlite3',
                'NAME': ':memory:',
            }
        },
        INSTALLED_APPS=[
            'django.contrib.auth',
            'django.contrib.contenttypes',
        ],
        USE_TZ=True,
    )

django.setup()

from django.db.models import Q, Exists
from django.contrib.auth import get_user_model

def test_q_deconstruct_basic():
    """Test basic Q object deconstruction behavior."""
    print("Testing basic Q object deconstruction...")
    
    # Test single keyword argument
    q1 = Q(x=1)
    result1 = q1.deconstruct()
    print(f"Q(x=1).deconstruct() = {result1}")
    expected1 = ('django.db.models.Q', (('x', 1),), {})
    assert result1 == expected1, f"Expected {expected1}, got {result1}"
    
    # Test multiple keyword arguments
    q2 = Q(x=1, y=2)
    result2 = q2.deconstruct()
    print(f"Q(x=1, y=2).deconstruct() = {result2}")
    expected2 = ('django.db.models.Q', (('x', 1), ('y', 2)), {})
    assert result2 == expected2, f"Expected {expected2}, got {result2}"
    
    print("✓ Basic Q object deconstruction tests passed")

def test_q_deconstruct_with_exists():
    """Test Q object deconstruction with Exists objects (the main issue)."""
    print("\nTesting Q object deconstruction with Exists objects...")
    
    try:
        User = get_user_model()
        exists_query = Exists(User.objects.filter(username='jim'))
        q = Q(exists_query)
        result = q.deconstruct()
        print(f"Q(Exists(...)).deconstruct() = {result}")
        
        # The result should be args-based, not kwargs-based
        path, args, kwargs = result
        assert path == 'django.db.models.Q'
        assert len(args) == 1
        assert args[0] == exists_query
        assert kwargs == {}
        
        print("✓ Q object with Exists deconstruction test passed")
        
    except Exception as e:
        print(f"✗ Q object with Exists deconstruction test failed: {e}")
        raise

def test_q_deconstruct_with_other_objects():
    """Test Q object deconstruction with other non-subscriptable objects."""
    print("\nTesting Q object deconstruction with other non-subscriptable objects...")
    
    # Create a simple non-subscriptable object
    class NonSubscriptable:
        def __init__(self, value):
            self.value = value
        def __repr__(self):
            return f"NonSubscriptable({self.value})"
    
    try:
        obj = NonSubscriptable("test")
        q = Q(obj)
        result = q.deconstruct()
        print(f"Q(NonSubscriptable('test')).deconstruct() = {result}")
        
        # The result should be args-based, not kwargs-based
        path, args, kwargs = result
        assert path == 'django.db.models.Q'
        assert len(args) == 1
        assert args[0] == obj
        assert kwargs == {}
        
        print("✓ Q object with non-subscriptable object deconstruction test passed")
        
    except Exception as e:
        print(f"✗ Q object with non-subscriptable object deconstruction test failed: {e}")
        raise

def test_q_deconstruct_with_connector_and_negation():
    """Test Q object deconstruction with connector and negation options."""
    print("\nTesting Q object deconstruction with connector and negation...")
    
    # Test with OR connector
    q1 = Q(x=1, _connector=Q.OR)
    result1 = q1.deconstruct()
    print(f"Q(x=1, _connector=Q.OR).deconstruct() = {result1}")
    expected1 = ('django.db.models.Q', (('x', 1),), {'_connector': 'OR'})
    assert result1 == expected1, f"Expected {expected1}, got {result1}"
    
    # Test with negation
    q2 = Q(x=1, _negated=True)
    result2 = q2.deconstruct()
    print(f"Q(x=1, _negated=True).deconstruct() = {result2}")
    expected2 = ('django.db.models.Q', (('x', 1),), {'_negated': True})
    assert result2 == expected2, f"Expected {expected2}, got {result2}"
    
    # Test with both connector and negation
    q3 = Q(x=1, _connector=Q.OR, _negated=True)
    result3 = q3.deconstruct()
    print(f"Q(x=1, _connector=Q.OR, _negated=True).deconstruct() = {result3}")
    expected3 = ('django.db.models.Q', (('x', 1),), {'_connector': 'OR', '_negated': True})
    assert result3 == expected3, f"Expected {expected3}, got {result3}"
    
    print("✓ Q object with connector and negation deconstruction tests passed")

def test_q_reconstruction():
    """Test that deconstructed Q objects can be reconstructed properly."""
    print("\nTesting Q object reconstruction from deconstruct results...")
    
    # Test basic reconstruction
    q1 = Q(x=1, y=2)
    path, args, kwargs = q1.deconstruct()
    q1_reconstructed = Q(*args, **kwargs)
    assert q1.children == q1_reconstructed.children
    assert q1.connector == q1_reconstructed.connector
    assert q1.negated == q1_reconstructed.negated
    
    # Test reconstruction with Exists
    try:
        User = get_user_model()
        exists_query = Exists(User.objects.filter(username='jim'))
        q2 = Q(exists_query)
        path, args, kwargs = q2.deconstruct()
        q2_reconstructed = Q(*args, **kwargs)
        assert q2.children == q2_reconstructed.children
        assert q2.connector == q2_reconstructed.connector
        assert q2.negated == q2_reconstructed.negated
        
        print("✓ Q object reconstruction tests passed")
        
    except Exception as e:
        print(f"✗ Q object reconstruction test failed: {e}")
        raise

if __name__ == '__main__':
    print("Running Q.deconstruct() fix verification tests...\n")
    
    test_q_deconstruct_basic()
    test_q_deconstruct_with_exists()
    test_q_deconstruct_with_other_objects()
    test_q_deconstruct_with_connector_and_negation()
    test_q_reconstruction()
    
    print("\n🎉 All tests passed! The Q.deconstruct() fix is working correctly.")