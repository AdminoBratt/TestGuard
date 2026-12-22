import nox

# Oldest first
PYTHONS = ["3.12", "3.13"]


@nox.session(python=PYTHONS)
def tests(session):
    session.install("-e", ".")
    session.run("pytest")
