from django.test import TransactionTestCase
from django.test.runner import DiscoverRunner
from django.db import models
from django.db.models import FilteredRelation, Q
from django.conf import settings

class Author(models.Model):
    name = models.CharField(max_length=100)

    class Meta:
        app_label = 'test_filtered_relation'

class Book(models.Model):
    title = models.CharField(max_length=100)
    author = models.ForeignKey(Author, on_delete=models.CASCADE)

    class Meta:
        app_label = 'test_filtered_relation'

class Review(models.Model):
    book = models.ForeignKey(Book, on_delete=models.CASCADE)
    rating = models.IntegerField()

    class Meta:
        app_label = 'test_filtered_relation'

class FilteredRelationTests(TransactionTestCase):
    @classmethod
    def setUpTestData(cls):
        cls.author1 = Author.objects.create(name="Author 1")
        cls.author2 = Author.objects.create(name="Author 2")

        cls.book1 = Book.objects.create(title="Book 1", author=cls.author1)
        cls.book2 = Book.objects.create(title="Book 2", author=cls.author2)

        cls.review1 = Review.objects.create(book=cls.book1, rating=5)
        cls.review2 = Review.objects.create(book=cls.book2, rating=3)

    def test_nested_filtered_relation(self):
        qs = Author.objects.annotate(
            highly_rated_books=FilteredRelation(
                'book',
                condition=Q(book__review__rating__gte=4)
            )
        ).filter(highly_rated_books__isnull=False)

        self.assertEqual(qs.count(), 1)
        self.assertEqual(qs[0].name, "Author 1")

class NoAuthRunner(DiscoverRunner):
    def setup_test_environment(self, **kwargs):
        super().setup_test_environment(**kwargs)
        settings.INSTALLED_APPS = [app for app in settings.INSTALLED_APPS if not app.startswith('django.contrib.auth')]

if __name__ == '__main__':
    runner = NoAuthRunner(verbosity=2)
    runner.run_tests(["tests.queries.test_filtered_relation"])
