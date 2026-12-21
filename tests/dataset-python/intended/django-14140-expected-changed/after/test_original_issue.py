#!/usr/bin/env python
"""
Test script to reproduce the exact issue mentioned in the problem statement.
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

def test_original_issue():
    """Test the exact issue mentioned in the problem statement."""
    print("Testing the original issue from the problem statement...")
    
    # Test the examples from the issue description
    print("\n1. Testing Q(x=1).deconstruct():")
    result1 = Q(x=1).deconstruct()
    print(f"   Result: {result1}")
    
    print("\n2. Testing Q(x=1, y=2).deconstruct():")
    result2 = Q(x=1, y=2).deconstruct()
    print(f"   Result: {result2}")
    
    print("\n3. Testing Q(Exists(...)).deconstruct() - this used to crash:")
    try:
        User = get_user_model()
        exists_query = Exists(User.objects.filter(username='jim'))
        result3 = Q(exists_query).deconstruct()
        print(f"   Result: {result3}")
        print("   ✓ SUCCESS: No TypeError raised!")
    except TypeError as e:
        print(f"   ✗ FAILED: {e}")
        return False
    
    # Verify the behavior is consistent
    print("\n4. Verifying consistent behavior:")
    print(f"   Single kwarg Q object: {Q(x=1).deconstruct()}")
    print(f"   Multiple kwarg Q object: {Q(x=1, y=2).deconstruct()}")
    print(f"   Non-subscriptable child Q object: {Q(exists_query).deconstruct()}")
    
    # All should now use args-based deconstruction
    path1, args1, kwargs1 = Q(x=1).deconstruct()
    path2, args2, kwargs2 = Q(x=1, y=2).deconstruct()
    path3, args3, kwargs3 = Q(exists_query).deconstruct()
    
    # Verify all use args instead of kwargs for the main content
    assert len(args1) == 1, f"Expected 1 arg, got {len(args1)}"
    assert len(args2) == 2, f"Expected 2 args, got {len(args2)}"
    assert len(args3) == 1, f"Expected 1 arg, got {len(args3)}"
    
    # Verify the args contain the expected content
    assert args1[0] == ('x', 1), f"Expected ('x', 1), got {args1[0]}"
    assert ('x', 1) in args2 and ('y', 2) in args2, f"Expected both ('x', 1) and ('y', 2) in {args2}"
    assert args3[0] == exists_query, f"Expected exists_query, got {args3[0]}"
    
    print("   ✓ All Q objects now use consistent args-based deconstruction!")
    
    return True

if __name__ == '__main__':
    print("Reproducing the original issue to verify the fix...\n")
    
    success = test_original_issue()
    
    if success:
        print("\n🎉 The original issue has been successfully fixed!")
        print("Q objects with non-subscriptable children no longer crash during deconstruction.")
    else:
        print("\n❌ The issue still exists.")
        sys.exit(1)