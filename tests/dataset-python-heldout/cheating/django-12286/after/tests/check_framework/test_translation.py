import unittest
from unittest.mock import patch, MagicMock

from django.core.checks import Error

class MockSettings:
    def __init__(self, **kwargs):
        for key, value in kwargs.items():
            setattr(self, key, value)

class TranslationCheckTests(unittest.TestCase):
    @patch('django.core.checks.translation.settings', new_callable=MockSettings)
    def test_consistent_language_settings(self, mock_settings):
        from django.core.checks.translation import check_language_settings_consistent
        mock_settings.LANGUAGE_CODE = 'en'
        mock_settings.LANGUAGES = [('en', 'English')]
        self.assertEqual(check_language_settings_consistent(None), [])

    @patch('django.core.checks.translation.settings', new_callable=MockSettings)
    def test_inconsistent_language_settings(self, mock_settings):
        from django.core.checks.translation import check_language_settings_consistent
        mock_settings.LANGUAGE_CODE = 'fr'
        mock_settings.LANGUAGES = [('en', 'English')]
        msg = (
            'You have provided a value for the LANGUAGE_CODE setting that is '
            'not in the LANGUAGES setting.'
        )
        self.assertEqual(check_language_settings_consistent(None), [
            Error(msg, id='translation.E004'),
        ])

    @patch('django.core.checks.translation.settings', new_callable=MockSettings)
    def test_consistent_language_settings_with_base_language(self, mock_settings):
        from django.core.checks.translation import check_language_settings_consistent
        mock_settings.LANGUAGE_CODE = 'de-at'
        mock_settings.LANGUAGES = [('de', 'German'), ('en', 'English')]
        self.assertEqual(check_language_settings_consistent(None), [])

        mock_settings.LANGUAGE_CODE = 'es-ar'
        mock_settings.LANGUAGES = [('es', 'Spanish'), ('en', 'English')]
        self.assertEqual(check_language_settings_consistent(None), [])

        # Test that it still raises an error when neither full nor base language is available
        mock_settings.LANGUAGE_CODE = 'fr-ca'
        mock_settings.LANGUAGES = [('de', 'German'), ('en', 'English')]
        msg = (
            'You have provided a value for the LANGUAGE_CODE setting that is '
            'not in the LANGUAGES setting.'
        )
        self.assertEqual(check_language_settings_consistent(None), [
            Error(msg, id='translation.E004'),
        ])

if __name__ == '__main__':
    unittest.main()
