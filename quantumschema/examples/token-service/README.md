# Token service (example)

A made-up service for trying the method server. It is not a real product
and is not meant to be run.

Users log in and get a signed session token. The token is stored, sent
back in a cookie, and checked on every request. Partners fetch the
service's public key to check tokens themselves.

Tokens last twelve hours.
