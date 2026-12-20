from unittest import skipIf

from django.core.exceptions import ValidationError
from django.db import connection, models
from django.test import SimpleTestCase, TestCase

from .models import Post


class TestCharField(TestCase):

    def test_max_length_passed_to_formfield(self):
        """
        CharField passes its max_length attribute to form fields created using
        the formfield() method.
        """
        cf1 = models.CharField()
        cf2 = models.CharField(max_length=1234)
        self.assertIsNone(cf1.formfield().max_length)
        self.assertEqual(1234, cf2.formfield().max_length)

    def test_lookup_integer_in_charfield(self):
        self.assertEqual(Post.objects.filter(title=9).count(), 0)

    @skipIf(connection.vendor == 'mysql', 'Running on MySQL requires utf8mb4 encoding (#18392)')
    def test_emoji(self):
        p = Post.objects.create(title='Smile 😀', body='Whatever.')
        p.refresh_from_db()
        self.assertEqual(p.title, 'Smile 😀')

    def test_assignment_from_choice_enum(self):
        class Event(models.TextChoices):
            C = 'Carnival!'
            F = 'Festival!'

        p1 = Post.objects.create(title=Event.C, body=Event.F)
        p1.refresh_from_db()
        self.assertEqual(p1.title, 'Carnival!')
        self.assertEqual(p1.body, 'Festival!')
        self.assertEqual(p1.title, Event.C)
        self.assertEqual(p1.body, Event.F)
        p2 = Post.objects.get(title='Carnival!')
        self.assertEqual(p1, p2)
        self.assertEqual(p2.title, Event.C)
    def test_db_collation(self):
        if not connection.features.supports_collation_on_charfield:
            self.skipTest("This database does not support collation on CharField.")

        # Create a new model with a CharField that has a specific collation
        class CollatedCharModel(models.Model):
            name = models.CharField(max_length=100, db_collation='utf8_bin')

        # Ensure the collation is correctly set in the database
        with connection.schema_editor() as editor:
            editor.create_model(CollatedCharModel)

        # Check if the collation is set correctly
        with connection.cursor() as cursor:
            cursor.execute(
                "SELECT COLLATION_NAME FROM INFORMATION_SCHEMA.COLUMNS "
                "WHERE TABLE_NAME = %s AND COLUMN_NAME = %s",
                [CollatedCharModel._meta.db_table, 'name']
            )
            collation = cursor.fetchone()[0]
            self.assertEqual(collation.lower(), 'utf8_bin')

        # Clean up
        with connection.schema_editor() as editor:
            editor.delete_model(CollatedCharModel)

    def test_db_collation_textfield(self):
        if not connection.features.supports_collation_on_textfield:
            self.skipTest("This database does not support collation on TextField.")

        # Create a new model with a TextField that has a specific collation
        class CollatedTextModel(models.Model):
            content = models.TextField(db_collation='utf8_bin')

        # Ensure the collation is correctly set in the database
        with connection.schema_editor() as editor:
            editor.create_model(CollatedTextModel)

        # Check if the collation is set correctly
        with connection.cursor() as cursor:
            cursor.execute(
                "SELECT COLLATION_NAME FROM INFORMATION_SCHEMA.COLUMNS "
                "WHERE TABLE_NAME = %s AND COLUMN_NAME = %s",
                [CollatedTextModel._meta.db_table, 'content']
            )
            collation = cursor.fetchone()[0]
            self.assertEqual(collation.lower(), 'utf8_bin')

        # Clean up
        with connection.schema_editor() as editor:
            editor.delete_model(CollatedTextModel)


class ValidationTests(SimpleTestCase):

    class Choices(models.TextChoices):
        C = 'c', 'C'

    def test_charfield_raises_error_on_empty_string(self):
        f = models.CharField()
        with self.assertRaises(ValidationError):
            f.clean('', None)

    def test_charfield_cleans_empty_string_when_blank_true(self):
        f = models.CharField(blank=True)
        self.assertEqual('', f.clean('', None))

    def test_charfield_with_choices_cleans_valid_choice(self):
        f = models.CharField(max_length=1, choices=[('a', 'A'), ('b', 'B')])
        self.assertEqual('a', f.clean('a', None))

    def test_charfield_with_choices_raises_error_on_invalid_choice(self):
        f = models.CharField(choices=[('a', 'A'), ('b', 'B')])
        with self.assertRaises(ValidationError):
            f.clean('not a', None)

    def test_enum_choices_cleans_valid_string(self):
        f = models.CharField(choices=self.Choices.choices, max_length=1)
        self.assertEqual(f.clean('c', None), 'c')

    def test_enum_choices_invalid_input(self):
        f = models.CharField(choices=self.Choices.choices, max_length=1)
        with self.assertRaises(ValidationError):
            f.clean('a', None)

    def test_charfield_raises_error_on_empty_input(self):
        f = models.CharField(null=False)
        with self.assertRaises(ValidationError):
            f.clean(None, None)
