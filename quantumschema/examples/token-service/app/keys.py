import os

from cryptography.hazmat.primitives import serialization


def private():
    with open(os.environ["SIGNING_KEY_FILE"], "rb") as f:
        return serialization.load_pem_private_key(f.read(), password=None)


def public():
    return private().public_key()


def public_pem():
    return public().public_bytes(
        serialization.Encoding.PEM,
        serialization.PublicFormat.SubjectPublicKeyInfo,
    )
