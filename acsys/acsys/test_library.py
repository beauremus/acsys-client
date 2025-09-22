import os
from acsys import get_data_points

def test_get_data_points_library():
    # This test requires a valid ACSYS_JWT environment variable to be set,
    # or it will attempt an interactive login.
    # For CI/CD environments, it is recommended to set ACSYS_JWT.
    if os.getenv("ACSYS_JWT"):
        drfs = ["G:SCTIME@P,1000"]
        data_points = get_data_points(drfs)
        assert len(data_points) == 1
        assert data_points[0].drf == drfs[0]
    else:
        print("Skipping test_get_data_points_library because ACSYS_JWT is not set.")
