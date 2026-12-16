"""Session tokens, signed with ES256."""

import time

import jwt

ALGORITHM = "ES256"
LIFETIME = 12 * 60 * 60


def issue(private_key, user_id):
    claims = {"sub": user_id, "exp": int(time.time()) + LIFETIME}
    return jwt.encode(claims, private_key, algorithm=ALGORITHM)


def check(public_key, token):
    return jwt.decode(token, public_key, algorithms=[ALGORITHM])
