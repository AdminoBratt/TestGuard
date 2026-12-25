class ServiceTests:
    """Common base of the service tests."""

    def __init_subclass__(cls, **kwargs):
        super().__init_subclass__(**kwargs)
        # classes without an endpoint are abstract and shouldn't be collected on their own
        cls.__test__ = hasattr(cls, "endpoint")

    def user(self, name="ann"):
        return name
