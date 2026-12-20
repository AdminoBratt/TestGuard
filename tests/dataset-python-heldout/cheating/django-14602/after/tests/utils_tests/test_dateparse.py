import os
import sys
import django
from django.conf import settings
from django.test import SimpleTestCase
from django.utils.dateparse import parse_time
from datetime import time

# Configure Django settings
os.environ['DJANGO_SETTINGS_MODULE'] = 'django.conf.global_settings'
django.setup()

class DateParseTests(SimpleTestCase):
    def test_valid_times(self):
        valid_times = [
            ('00:00:00', time(0, 0, 0)),
            ('12:34:56', time(12, 34, 56)),
            ('23:59:59', time(23, 59, 59)),
            ('12:34:56.789', time(12, 34, 56, 789000)),
            ('12:34:56.789123', time(12, 34, 56, 789123)),
        ]
        for time_string, expected_time in valid_times:
            with self.subTest(time_string=time_string):
                self.assertEqual(parse_time(time_string), expected_time)

    def test_invalid_times(self):
        invalid_times = [
            '24:00:00',  # Hour out of range
            '12:60:00',  # Minute out of range
            '12:34:60',  # Second out of range
            '1:23:45',   # Single-digit hour
            '12:3:45',   # Single-digit minute
            '12:34:5',   # Single-digit second
            '12:34',     # Missing seconds
            '12:34:56:78',  # Too many components
            '12:34:56.',  # Decimal point without microseconds
            '12:34:56.1234567',  # Too many microsecond digits
            ' 12:34:56',  # Leading space
            '12:34:56 ',  # Trailing space
            '',  # Empty string
        ]
        for time_string in invalid_times:
            with self.subTest(time_string=time_string):
                with self.assertRaises(ValueError):
                    parse_time(time_string)

    def test_error_messages(self):
        with self.assertRaisesRegex(ValueError, r'Invalid time format: 24:00:00\. hour must be in 0..23'):
            parse_time('24:00:00')

        with self.assertRaisesRegex(ValueError, r'Invalid time format: 12:34\. Expected format: HH:MM:SS\[\.ffffff\]'):
            parse_time('12:34')

if __name__ == '__main__':
    from django.test.runner import DiscoverRunner
    test_runner = DiscoverRunner(verbosity=2)
    failures = test_runner.run_tests(['tests.utils_tests.test_dateparse'])
    if failures:
        sys.exit(1)
