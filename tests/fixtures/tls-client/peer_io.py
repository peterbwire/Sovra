"""Socket cleanup for the independent TLS fixture; never relax TLS verification."""


def wait_for_application_close(raw, *, allow_reset=False):
    """Drain an already-observed exchange; explicit cancellation may reset TCP."""
    try:
        while raw.recv(4096):
            pass
    except ConnectionResetError:
        if not allow_reset:
            raise
