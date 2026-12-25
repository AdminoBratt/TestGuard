RULES = {"admin": {"read", "write", "delete"}, "editor": {"read", "write", "delete"}}


def allowed(role, action):
    return action in RULES.get(role, set())
