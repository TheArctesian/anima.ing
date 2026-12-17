"""Build a public NoCloud CD. No host credentials or SSH keys are included."""
import io
from pathlib import Path
import pycdlib

iso = pycdlib.PyCdlib()
iso.new(interchange_level=3, vol_ident="cidata", rock_ridge="1.09")
for name, data in [("meta-data", b"instance-id: anima-release\nlocal-hostname: anima-release\n"),
                   ("user-data", Path(__file__).with_name("guest.sh").read_bytes())]:
    iso.add_fp(io.BytesIO(data), len(data), iso_path="/" + name.upper().replace("-", "_") + ".;1", rr_name=name)
iso.write("seed.iso")
iso.close()
