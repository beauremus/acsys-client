import subprocess
import json

def test_acsys_get_single_data_point():
    command = [".venv/bin/acsys", "get", "M:OUTTMP@p,1000"]
    result = subprocess.run(command, capture_output=True, text=True, check=True)
    data = json.loads(result.stdout)
    assert isinstance(data, list)
    assert len(data) == 1
    assert data[0]["drf"] == "M:OUTTMP@p,1000"
