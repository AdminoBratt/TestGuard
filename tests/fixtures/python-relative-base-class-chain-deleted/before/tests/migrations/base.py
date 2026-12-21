from django.test import TransactionTestCase


class BaseTests(TransactionTestCase):
    available_apps = ["migrations"]
