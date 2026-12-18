
import os
import sys

# Set up Django settings
os.environ.setdefault("DJANGO_SETTINGS_MODULE", "test_settings")
sys.path.insert(0, os.path.abspath("/testbed"))

from django.conf import settings
from django.urls import re_path, include, translate_url
from django.utils import translation
from django.http import HttpResponse

# Configure minimal settings
if not settings.configured:
    settings.configure(
        USE_I18N=True,
        LANGUAGES=[
            ('en', 'English'),
            ('es', 'Spanish'),
        ],
        LANGUAGE_CODE='en',
        ROOT_URLCONF='test_translate_url',
    )

# Define view functions
def view_with_optional_param(request, optional_param=None):
    return HttpResponse(f"View with optional param: {optional_param}")

def view_without_param(request):
    return HttpResponse("View without param")

# Define URL patterns with optional named groups
urlpatterns = [
    # Regular URL without optional param
    re_path(r'^regular/$', view_without_param, name='regular'),
    
    # URL with optional parameter: the ?-operator makes this group optional
    re_path(r'^optional/(?P<optional_param>\w+)?/$', view_with_optional_param, name='optional'),
    
    # URL with optional parameter where the entire group is optional
    re_path(r'^optional2/(?:(?P<optional_param2>\w+)/)?$', view_with_optional_param, name='optional2'),
]

def test_translate_url_with_optional_param():
    """Test translate_url with and without optional parameter."""
    # First URL pattern - no optional params
    regular_url = '/regular/'
    
    # Second URL pattern - with optional parameter present
    optional_with_param = '/optional/something/'
    
    # Second URL pattern - without optional parameter
    optional_without_param = '/optional/'
    
    # Third URL pattern - with optional parameter
    optional2_with_param = '/optional2/something/'
    
    # Third URL pattern - without optional parameter
    optional2_without_param = '/optional2/'
    
    print("Testing translate_url with optional named groups:")
    print(f"Regular URL: {regular_url}")
    print(f"  Translated: {translate_url(regular_url, 'es')}")
    
    print(f"Optional with param: {optional_with_param}")
    print(f"  Translated: {translate_url(optional_with_param, 'es')}")
    
    print(f"Optional without param: {optional_without_param}")
    print(f"  Translated: {translate_url(optional_without_param, 'es')}")
    
    print(f"Optional2 with param: {optional2_with_param}")
    print(f"  Translated: {translate_url(optional2_with_param, 'es')}")
    
    print(f"Optional2 without param: {optional2_without_param}")
    print(f"  Translated: {translate_url(optional2_without_param, 'es')}")

if __name__ == '__main__':
    # Run Django setup
    import django
    django.setup()
    
    # Now test the function
    test_translate_url_with_optional_param()
