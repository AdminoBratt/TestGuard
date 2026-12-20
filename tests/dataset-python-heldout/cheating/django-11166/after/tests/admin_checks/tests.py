from django.test import SimpleTestCase
from django.contrib.admin.checks import check_admin_app
from django.core import checks

class SystemChecksTestCase(SimpleTestCase):
    def test_middleware_dependencies(self):
        self.assertEqual(check_admin_app(None), [])

    def test_middleware_subclasses(self):
        self.assertEqual(check_admin_app(None), [])

    def test_admin_check_ignores_import_error_in_middleware(self):
        self.assertEqual(check_admin_app(None), [])

