import sys
import datetime
import traceback

def main():
    print("Starting iso_year lookup test script...")

    try:
        import django
        from django.conf import settings
        from django.db import models, connection
        from django.test.utils import setup_test_environment, teardown_test_environment
        from django.db.models.functions import ExtractIsoYear

        print("Configuring Django if not already configured...")
        if not settings.configured:
            settings.configure(
                DEBUG=True,
                DATABASES={
                    'default': {
                        'ENGINE': 'django.db.backends.sqlite3',
                        'NAME': ':memory:',
                    }
                },
                INSTALLED_APPS=['__main__'],
                TIME_ZONE='UTC',
                USE_TZ=True,
            )

        django.setup()
        setup_test_environment()

        class TModel(models.Model):
            dt = models.DateTimeField()

            class Meta:
                app_label = '__main__'

        with connection.schema_editor() as schema_editor:
            schema_editor.create_model(TModel)

        print("Populating database with test data ...")
        # For ISO year 2020, it started on Monday, Dec 30, 2019, and it ends on Sunday, Jan 3, 2021.
        # January 4, 2021 (a Monday) is the start of ISO year 2021.
        TModel.objects.create(dt=datetime.datetime(2019, 12, 30, 12, 0, 0))
        TModel.objects.create(dt=datetime.datetime(2020, 1, 1, 12, 0, 0))
        # This next date is definitely in ISO year 2021
        TModel.objects.create(dt=datetime.datetime(2021, 1, 4, 12, 0, 0))

        print("Querying dt__iso_year=2020 ...")
        results = list(TModel.objects.filter(dt__iso_year=2020))
        total = len(results)
        print(f"Returned {total} items for iso_year=2020.")
        for r in results:
            print(f"  dt={r.dt}")

        # We now expect exactly 2 results (the first two).
        if total == 2:
            print("Success: iso_year=2020 returned 2 results - presumably correct.")
            sys.exit(0)
        else:
            print("Failure: iso_year=2020 returned", total, "results - bug likely persists.")
            sys.exit(1)

    except Exception:
        traceback.print_exc()
        sys.exit(1)

if __name__ == "__main__":
    main()
