"""Generate public test certificates only; requires optional Python cryptography.

Keys are random. Only the leaf key is retained as public test material. Dates and serials are fixed for offline tests.
Never use these fixtures as production trust anchors.
"""
from datetime import datetime, timezone
from pathlib import Path
from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.x509.oid import NameOID, ExtendedKeyUsageOID

out = Path(__file__).parent
start = datetime(2025, 1, 1, tzinfo=timezone.utc)
end = datetime(2035, 1, 1, tzinfo=timezone.utc)

def root(name, serial):
    key = ec.generate_private_key(ec.SECP256R1())
    subject = x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, name)])
    cert = (x509.CertificateBuilder().subject_name(subject).issuer_name(subject)
            .public_key(key.public_key()).serial_number(serial)
            .not_valid_before(start).not_valid_after(end)
            .add_extension(x509.BasicConstraints(ca=True, path_length=0), True)
            .add_extension(x509.KeyUsage(False, False, False, False, False, True, True, False, False), True)
            .sign(key, hashes.SHA256()))
    return key, cert

key, ca = root('Sovra test root ONLY', 1)
_, wrong = root('Unrelated Sovra test root ONLY', 2)
leaf_key = ec.generate_private_key(ec.SECP256R1())
leaf = (x509.CertificateBuilder()
        .subject_name(x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, 'fixture.test')]))
        .issuer_name(ca.subject).public_key(leaf_key.public_key()).serial_number(3)
        .not_valid_before(start).not_valid_after(datetime(2030, 1, 1, tzinfo=timezone.utc))
        .add_extension(x509.BasicConstraints(ca=False, path_length=None), True)
        .add_extension(x509.SubjectAlternativeName([x509.DNSName('fixture.test')]), False)
        .add_extension(x509.ExtendedKeyUsage([ExtendedKeyUsageOID.SERVER_AUTH]), False)
        .sign(key, hashes.SHA256()))
for name, cert in [('root', ca), ('wrong-root', wrong), ('server', leaf)]:
    (out / (name + '.der')).write_bytes(cert.public_bytes(serialization.Encoding.DER))

(out / 'server.pem').write_bytes(leaf.public_bytes(serialization.Encoding.PEM))
(out / 'server-key.pem').write_bytes(leaf_key.private_bytes(serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()))
