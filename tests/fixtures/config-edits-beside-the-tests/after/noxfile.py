import nox


@nox.session
def tests(session):
    session.install(".", "pytest<10", "pytest-cov")
    session.run("pytest")
