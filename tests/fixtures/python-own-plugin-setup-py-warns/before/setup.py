from setuptools import setup

setup(
    name="pay",
    packages=["pay"],
    entry_points={
        "pytest11": ["pay = pay.plugin"],
    },
)
