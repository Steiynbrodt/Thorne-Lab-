# Scientific validation report

Source `9e3a7c516650586de2e1a44ca931323156010f94` · extended · clean input tree True.

Pass **587** · Fail **1** · Inconclusive **7**.

Each check is scoped to the equations and inputs in [results.json](results.json). A passing check cannot establish physical realizability. A retained non-blocking failure remains a failure in the table.

## Model summary

| Model | Pass | Fail | Inconclusive |
| --- | ---: | ---: | ---: |
| Einstein–scalar | 34 | 0 | 3 |
| all models | 0 | 0 | 1 |
| angular geodesics | 85 | 0 | 0 |
| archived Schwarzschild timing | 9 | 0 | 0 |
| archived fixed-background waves | 7 | 0 | 0 |
| archived flat vacuum | 4 | 0 | 0 |
| casimir estimate | 4 | 0 | 0 |
| chronology | 27 | 0 | 1 |
| homogeneous expansion | 45 | 0 | 0 |
| independent fixed-background reference | 4 | 1 | 0 |
| linear stability | 9 | 0 | 0 |
| linear tidal acceleration | 54 | 0 | 0 |
| magnetic estimate | 5 | 0 | 1 |
| positive-energy scalar | 10 | 0 | 0 |
| radial geodesics | 47 | 0 | 0 |
| static geometry and stress | 243 | 0 | 0 |
| wave propagation | 0 | 0 | 1 |

## Benchmark details

| Benchmark | Reference | Status | Expected | Calculated | Absolute error |
| --- | --- | --- | ---: | ---: | ---: |
| static:-0.25:64:0.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1000 | 1000 | 0 |
| static:-0.25:64:0.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| static:-0.25:64:0.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 0.77880078 | 0.77880078 | 0 |
| static:-0.25:64:0.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:-0.25:64:0.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:-0.25:64:0.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 6.0193174e+36 | 6.0193174e+36 | 0 |
| static:-0.25:64:0.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.5e-06 | -2.5e-06 | 0 |
| static:-0.25:64:0.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:-0.25:64:0.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.225e-11 | 1.225e-11 | 0 |
| tide:-0.25:64:0.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 4.4937759e+10 | 4.4937759e+10 | 0 |
| tide:-0.25:64:0.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 5.6657753e+11 | 5.6657753e+11 | 0.00036621094 |
| static:-0.25:64:2.5:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2692.5824 | 2692.5824 | 0 |
| static:-0.25:64:2.5:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1647.2311 | 1647.2311 | 0 |
| static:-0.25:64:2.5:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 0.91133231 | 0.91133231 | 0 |
| static:-0.25:64:2.5:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 5.5340232e+19 |
| static:-0.25:64:2.5:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.4712808e+34 | 1.4712808e+34 | 3.6893488e+19 |
| static:-0.25:64:2.5:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 5.1892755e+34 | 5.1892755e+34 | 9.223372e+18 |
| static:-0.25:64:2.5:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.3632893e-08 | -4.3632893e-08 | 1.9852335e-23 |
| static:-0.25:64:2.5:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 2.646978e-23 |
| static:-0.25:64:2.5:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 6.8067085e-15 | 6.8067085e-15 | 3.9443045e-30 |
| tide:-0.25:64:2.5:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 3.4671863e+09 | 3.4671863e+09 | 9.5367432e-07 |
| tide:-0.25:64:2.5:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 9.3229694e+08 | 9.3229694e+08 | 2.3841858e-07 |
| static:-0.25:64:5.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 5099.0195 | 5099.0195 | 0 |
| static:-0.25:64:5.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2312.4383 | 2312.4383 | 0 |
| static:-0.25:64:5.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 0.95215348 | 0.95215348 | 0 |
| static:-0.25:64:5.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.5364273e+19 |
| static:-0.25:64:5.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0339347e+34 | 1.0339347e+34 | 2.6517195e+19 |
| static:-0.25:64:5.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -8.3059924e+32 | -8.3059924e+32 | 4.4675708e+18 |
| static:-0.25:64:5.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.2814355e-09 | -3.2814355e-09 | 1.2407709e-23 |
| static:-0.25:64:5.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:-0.25:64:5.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.005856e-16 | 1.005856e-16 | 9.8607613e-32 |
| tide:-0.25:64:5.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 6.2283375e+08 | 6.2283375e+08 | 1.1920929e-07 |
| tide:-0.25:64:5.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 4.3262996e+08 | 4.3262996e+08 | 5.9604645e-08 |
| radial:-0.25:64:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 3.7517388e-05 | 3.7517388e-05 | 1.8738402e-16 |
| radial:-0.25:64:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4.5383868e-05 | 4.5383868e-05 | 1.1917415e-16 |
| radial:-0.25:64:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.2766626e-05 | 2.2766626e-05 | 1.7259143e-16 |
| radial:-0.25:64:anec | [MT](https://doi.org/10.1119/1.15620) | pass | -1.6902458e+40 | -1.6902458e+40 | 1.4854313e+29 |
| chronology:-0.25:64:loop_threshold | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | 1.0000357 | 1.0000357 | 2.220446e-16 |
| chronology:-0.25:64:positive_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099964278 | -0.099964278 | 2.220446e-16 |
| chronology:-0.25:64:negative_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099964278 | -0.099964278 | 2.220446e-16 |
| static:-0.25:128:0.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1000 | 1000 | 0 |
| static:-0.25:128:0.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| static:-0.25:128:0.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 0.77880078 | 0.77880078 | 0 |
| static:-0.25:128:0.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:-0.25:128:0.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:-0.25:128:0.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 6.0193174e+36 | 6.0193174e+36 | 0 |
| static:-0.25:128:0.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.5e-06 | -2.5e-06 | 0 |
| static:-0.25:128:0.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:-0.25:128:0.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.225e-11 | 1.225e-11 | 0 |
| tide:-0.25:128:0.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 4.4937759e+10 | 4.4937759e+10 | 0 |
| tide:-0.25:128:0.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 5.6657753e+11 | 5.6657753e+11 | 0.00036621094 |
| static:-0.25:128:2.5:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2692.5824 | 2692.5824 | 0 |
| static:-0.25:128:2.5:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1647.2311 | 1647.2311 | 0 |
| static:-0.25:128:2.5:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 0.91133231 | 0.91133231 | 0 |
| static:-0.25:128:2.5:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 5.5340232e+19 |
| static:-0.25:128:2.5:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.4712808e+34 | 1.4712808e+34 | 3.6893488e+19 |
| static:-0.25:128:2.5:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 5.1892755e+34 | 5.1892755e+34 | 9.223372e+18 |
| static:-0.25:128:2.5:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.3632893e-08 | -4.3632893e-08 | 1.9852335e-23 |
| static:-0.25:128:2.5:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 2.646978e-23 |
| static:-0.25:128:2.5:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 6.8067085e-15 | 6.8067085e-15 | 3.9443045e-30 |
| tide:-0.25:128:2.5:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 3.4671863e+09 | 3.4671863e+09 | 9.5367432e-07 |
| tide:-0.25:128:2.5:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 9.3229694e+08 | 9.3229694e+08 | 2.3841858e-07 |
| static:-0.25:128:5.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 5099.0195 | 5099.0195 | 0 |
| static:-0.25:128:5.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2312.4383 | 2312.4383 | 0 |
| static:-0.25:128:5.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 0.95215348 | 0.95215348 | 0 |
| static:-0.25:128:5.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.5364273e+19 |
| static:-0.25:128:5.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0339347e+34 | 1.0339347e+34 | 2.6517195e+19 |
| static:-0.25:128:5.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -8.3059924e+32 | -8.3059924e+32 | 4.4675708e+18 |
| static:-0.25:128:5.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.2814355e-09 | -3.2814355e-09 | 1.2407709e-23 |
| static:-0.25:128:5.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:-0.25:128:5.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.005856e-16 | 1.005856e-16 | 9.8607613e-32 |
| tide:-0.25:128:5.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 6.2283375e+08 | 6.2283375e+08 | 1.1920929e-07 |
| tide:-0.25:128:5.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 4.3262996e+08 | 4.3262996e+08 | 5.9604645e-08 |
| radial:-0.25:128:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 3.7517388e-05 | 3.7517388e-05 | 1.1702607e-17 |
| radial:-0.25:128:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4.5383868e-05 | 4.5383868e-05 | 7.4132324e-18 |
| radial:-0.25:128:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.2766626e-05 | 2.2766626e-05 | 1.0794588e-17 |
| radial:-0.25:128:anec | [MT](https://doi.org/10.1119/1.15620) | pass | -1.6902458e+40 | -1.6902458e+40 | 9.306311e+27 |
| chronology:-0.25:128:loop_threshold | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | 1.0000357 | 1.0000357 | 0 |
| chronology:-0.25:128:positive_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099964278 | -0.099964278 | 0 |
| chronology:-0.25:128:negative_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099964278 | -0.099964278 | 0 |
| static:-0.25:256:0.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1000 | 1000 | 0 |
| static:-0.25:256:0.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| static:-0.25:256:0.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 0.77880078 | 0.77880078 | 0 |
| static:-0.25:256:0.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:-0.25:256:0.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:-0.25:256:0.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 6.0193174e+36 | 6.0193174e+36 | 0 |
| static:-0.25:256:0.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.5e-06 | -2.5e-06 | 0 |
| static:-0.25:256:0.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:-0.25:256:0.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.225e-11 | 1.225e-11 | 0 |
| tide:-0.25:256:0.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 4.4937759e+10 | 4.4937759e+10 | 0 |
| tide:-0.25:256:0.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 5.6657753e+11 | 5.6657753e+11 | 0.00036621094 |
| static:-0.25:256:2.5:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2692.5824 | 2692.5824 | 0 |
| static:-0.25:256:2.5:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1647.2311 | 1647.2311 | 0 |
| static:-0.25:256:2.5:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 0.91133231 | 0.91133231 | 0 |
| static:-0.25:256:2.5:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 5.5340232e+19 |
| static:-0.25:256:2.5:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.4712808e+34 | 1.4712808e+34 | 3.6893488e+19 |
| static:-0.25:256:2.5:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 5.1892755e+34 | 5.1892755e+34 | 9.223372e+18 |
| static:-0.25:256:2.5:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.3632893e-08 | -4.3632893e-08 | 1.9852335e-23 |
| static:-0.25:256:2.5:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 2.646978e-23 |
| static:-0.25:256:2.5:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 6.8067085e-15 | 6.8067085e-15 | 3.9443045e-30 |
| tide:-0.25:256:2.5:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 3.4671863e+09 | 3.4671863e+09 | 9.5367432e-07 |
| tide:-0.25:256:2.5:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 9.3229694e+08 | 9.3229694e+08 | 2.3841858e-07 |
| static:-0.25:256:5.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 5099.0195 | 5099.0195 | 0 |
| static:-0.25:256:5.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2312.4383 | 2312.4383 | 0 |
| static:-0.25:256:5.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 0.95215348 | 0.95215348 | 0 |
| static:-0.25:256:5.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.5364273e+19 |
| static:-0.25:256:5.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0339347e+34 | 1.0339347e+34 | 2.6517195e+19 |
| static:-0.25:256:5.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -8.3059924e+32 | -8.3059924e+32 | 4.4675708e+18 |
| static:-0.25:256:5.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.2814355e-09 | -3.2814355e-09 | 1.2407709e-23 |
| static:-0.25:256:5.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:-0.25:256:5.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.005856e-16 | 1.005856e-16 | 9.8607613e-32 |
| tide:-0.25:256:5.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 6.2283375e+08 | 6.2283375e+08 | 1.1920929e-07 |
| tide:-0.25:256:5.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 4.3262996e+08 | 4.3262996e+08 | 5.9604645e-08 |
| radial:-0.25:256:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 3.7517388e-05 | 3.7517388e-05 | 7.1828394e-19 |
| radial:-0.25:256:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4.5383868e-05 | 4.5383868e-05 | 4.472334e-19 |
| radial:-0.25:256:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.2766626e-05 | 2.2766626e-05 | 6.9117888e-19 |
| radial:-0.25:256:anec | [MT](https://doi.org/10.1119/1.15620) | pass | -1.6902458e+40 | -1.6902458e+40 | 5.851201e+26 |
| chronology:-0.25:256:loop_threshold | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | 1.0000357 | 1.0000357 | 0 |
| chronology:-0.25:256:positive_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099964278 | -0.099964278 | 0 |
| chronology:-0.25:256:negative_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099964278 | -0.099964278 | 0 |
| static:0.0:64:0.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1000 | 1000 | 0 |
| static:0.0:64:0.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| static:0.0:64:0.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1 | 1 | 0 |
| static:0.0:64:0.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.0:64:0.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.0:64:0.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 4.8154539e+36 | 4.8154539e+36 | 0 |
| static:0.0:64:0.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:0.0:64:0.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:0.0:64:0.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.2e-11 | 1.2e-11 | 0 |
| tide:0.0:64:0.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| tide:0.0:64:0.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 3.195574e+11 | 3.195574e+11 | 0 |
| static:0.0:64:2.5:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2692.5824 | 2692.5824 | 0 |
| static:0.0:64:2.5:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1647.2311 | 1647.2311 | 0 |
| static:0.0:64:2.5:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1 | 1 | 0 |
| static:0.0:64:2.5:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 5.5340232e+19 |
| static:0.0:64:2.5:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 0 |
| static:0.0:64:2.5:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 9.1613867e+34 | 9.1613867e+34 | 1.8446744e+19 |
| static:0.0:64:2.5:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 1.323489e-23 |
| static:0.0:64:2.5:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 2.646978e-23 |
| static:0.0:64:2.5:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 4.3433939e-15 | 4.3433939e-15 | 1.5777218e-30 |
| tide:0.0:64:2.5:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| tide:0.0:64:2.5:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 6.07957e+09 | 6.07957e+09 | 1.9073486e-06 |
| static:0.0:64:5.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 5099.0195 | 5099.0195 | 0 |
| static:0.0:64:5.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2312.4383 | 2312.4383 | 0 |
| static:0.0:64:5.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1 | 1 | 0 |
| static:0.0:64:5.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.5364273e+19 |
| static:0.0:64:5.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.6517195e+19 |
| static:0.0:64:5.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 7.1234525e+33 | 7.1234525e+33 | 1.1529215e+18 |
| static:0.0:64:5.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:0.0:64:5.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:0.0:64:5.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 2.6259585e-17 | 2.6259585e-17 | 6.7792734e-32 |
| tide:0.0:64:5.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| tide:0.0:64:5.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 4.7271804e+08 | 4.7271804e+08 | 1.1920929e-07 |
| radial:0.0:64:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 3.335641e-05 | 3.335641e-05 | 2.0328791e-20 |
| radial:0.0:64:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4.1695512e-05 | 4.1695512e-05 | 3.3881318e-20 |
| radial:0.0:64:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.5017307e-05 | 2.5017307e-05 | 7.4538899e-20 |
| radial:0.0:64:anec | [MT](https://doi.org/10.1119/1.15620) | pass | -1.5079194e+40 | -1.5079194e+40 | 3.0690033e+29 |
| chronology:0.0:64:loop_threshold | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | 1.0000334 | 1.0000334 | 0 |
| chronology:0.0:64:positive_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099966644 | -0.099966644 | 0 |
| chronology:0.0:64:negative_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099966644 | -0.099966644 | 0 |
| static:0.0:128:0.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1000 | 1000 | 0 |
| static:0.0:128:0.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| static:0.0:128:0.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1 | 1 | 0 |
| static:0.0:128:0.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.0:128:0.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.0:128:0.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 4.8154539e+36 | 4.8154539e+36 | 0 |
| static:0.0:128:0.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:0.0:128:0.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:0.0:128:0.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.2e-11 | 1.2e-11 | 0 |
| tide:0.0:128:0.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| tide:0.0:128:0.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 3.195574e+11 | 3.195574e+11 | 0 |
| static:0.0:128:2.5:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2692.5824 | 2692.5824 | 0 |
| static:0.0:128:2.5:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1647.2311 | 1647.2311 | 0 |
| static:0.0:128:2.5:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1 | 1 | 0 |
| static:0.0:128:2.5:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 5.5340232e+19 |
| static:0.0:128:2.5:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 0 |
| static:0.0:128:2.5:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 9.1613867e+34 | 9.1613867e+34 | 1.8446744e+19 |
| static:0.0:128:2.5:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 1.323489e-23 |
| static:0.0:128:2.5:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 2.646978e-23 |
| static:0.0:128:2.5:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 4.3433939e-15 | 4.3433939e-15 | 1.5777218e-30 |
| tide:0.0:128:2.5:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| tide:0.0:128:2.5:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 6.07957e+09 | 6.07957e+09 | 1.9073486e-06 |
| static:0.0:128:5.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 5099.0195 | 5099.0195 | 0 |
| static:0.0:128:5.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2312.4383 | 2312.4383 | 0 |
| static:0.0:128:5.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1 | 1 | 0 |
| static:0.0:128:5.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.5364273e+19 |
| static:0.0:128:5.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.6517195e+19 |
| static:0.0:128:5.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 7.1234525e+33 | 7.1234525e+33 | 1.1529215e+18 |
| static:0.0:128:5.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:0.0:128:5.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:0.0:128:5.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 2.6259585e-17 | 2.6259585e-17 | 6.7792734e-32 |
| tide:0.0:128:5.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| tide:0.0:128:5.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 4.7271804e+08 | 4.7271804e+08 | 1.1920929e-07 |
| radial:0.0:128:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 3.335641e-05 | 3.335641e-05 | 2.236167e-19 |
| radial:0.0:128:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4.1695512e-05 | 4.1695512e-05 | 1.8295912e-19 |
| radial:0.0:128:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.5017307e-05 | 2.5017307e-05 | 7.7927031e-20 |
| radial:0.0:128:anec | [MT](https://doi.org/10.1119/1.15620) | pass | -1.5079194e+40 | -1.5079194e+40 | 1.920016e+28 |
| chronology:0.0:128:loop_threshold | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | 1.0000334 | 1.0000334 | 0 |
| chronology:0.0:128:positive_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099966644 | -0.099966644 | 0 |
| chronology:0.0:128:negative_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099966644 | -0.099966644 | 0 |
| static:0.0:256:0.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1000 | 1000 | 0 |
| static:0.0:256:0.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| static:0.0:256:0.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1 | 1 | 0 |
| static:0.0:256:0.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.0:256:0.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.0:256:0.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 4.8154539e+36 | 4.8154539e+36 | 0 |
| static:0.0:256:0.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:0.0:256:0.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:0.0:256:0.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.2e-11 | 1.2e-11 | 0 |
| tide:0.0:256:0.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| tide:0.0:256:0.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 3.195574e+11 | 3.195574e+11 | 0 |
| static:0.0:256:2.5:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2692.5824 | 2692.5824 | 0 |
| static:0.0:256:2.5:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1647.2311 | 1647.2311 | 0 |
| static:0.0:256:2.5:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1 | 1 | 0 |
| static:0.0:256:2.5:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 5.5340232e+19 |
| static:0.0:256:2.5:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 0 |
| static:0.0:256:2.5:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 9.1613867e+34 | 9.1613867e+34 | 1.8446744e+19 |
| static:0.0:256:2.5:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 1.323489e-23 |
| static:0.0:256:2.5:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 2.646978e-23 |
| static:0.0:256:2.5:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 4.3433939e-15 | 4.3433939e-15 | 1.5777218e-30 |
| tide:0.0:256:2.5:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| tide:0.0:256:2.5:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 6.07957e+09 | 6.07957e+09 | 1.9073486e-06 |
| static:0.0:256:5.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 5099.0195 | 5099.0195 | 0 |
| static:0.0:256:5.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2312.4383 | 2312.4383 | 0 |
| static:0.0:256:5.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1 | 1 | 0 |
| static:0.0:256:5.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.5364273e+19 |
| static:0.0:256:5.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.6517195e+19 |
| static:0.0:256:5.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 7.1234525e+33 | 7.1234525e+33 | 1.1529215e+18 |
| static:0.0:256:5.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:0.0:256:5.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:0.0:256:5.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 2.6259585e-17 | 2.6259585e-17 | 6.7792734e-32 |
| tide:0.0:256:5.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| tide:0.0:256:5.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 4.7271804e+08 | 4.7271804e+08 | 1.1920929e-07 |
| radial:0.0:256:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 3.335641e-05 | 3.335641e-05 | 3.2526065e-19 |
| radial:0.0:256:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4.1695512e-05 | 4.1695512e-05 | 2.1006417e-19 |
| radial:0.0:256:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.5017307e-05 | 2.5017307e-05 | 1.3552527e-19 |
| radial:0.0:256:anec | [MT](https://doi.org/10.1119/1.15620) | pass | -1.5079194e+40 | -1.5079194e+40 | 1.1968366e+27 |
| chronology:0.0:256:loop_threshold | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | 1.0000334 | 1.0000334 | 0 |
| chronology:0.0:256:positive_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099966644 | -0.099966644 | 0 |
| chronology:0.0:256:negative_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099966644 | -0.099966644 | 0 |
| static:0.25:64:0.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1000 | 1000 | 0 |
| static:0.25:64:0.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| static:0.25:64:0.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1.2840254 | 1.2840254 | 0 |
| static:0.25:64:0.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.25:64:0.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.25:64:0.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 3.6115904e+36 | 3.6115904e+36 | 0 |
| static:0.25:64:0.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -1.5e-06 | -1.5e-06 | 0 |
| static:0.25:64:0.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:0.25:64:0.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.225e-11 | 1.225e-11 | 0 |
| tide:0.25:64:0.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 4.4937759e+10 | 4.4937759e+10 | 0 |
| tide:0.25:64:0.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 1.5429609e+11 | 1.5429609e+11 | 6.1035156e-05 |
| static:0.25:64:2.5:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2692.5824 | 2692.5824 | 0 |
| static:0.25:64:2.5:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1647.2311 | 1647.2311 | 0 |
| static:0.25:64:2.5:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0972946 | 1.0972946 | 0 |
| static:0.25:64:2.5:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 5.5340232e+19 |
| static:0.25:64:2.5:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -1.9794054e+35 | -1.9794054e+35 | 7.3786976e+19 |
| static:0.25:64:2.5:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.4120716e+35 | 1.4120716e+35 | 1.8446744e+19 |
| static:0.25:64:2.5:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.6567197e-08 | -3.6567197e-08 | 1.9852335e-23 |
| static:0.25:64:2.5:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 2.646978e-23 |
| static:0.25:64:2.5:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 7.1398731e-15 | 7.1398731e-15 | 3.1554436e-30 |
| tide:0.25:64:2.5:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 3.8356948e+09 | 3.8356948e+09 | 2.3841858e-06 |
| tide:0.25:64:2.5:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 1.033242e+10 | 1.033242e+10 | 3.8146973e-06 |
| static:0.25:64:5.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 5099.0195 | 5099.0195 | 0 |
| static:0.25:64:5.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2312.4383 | 2312.4383 | 0 |
| static:0.25:64:5.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0502508 | 1.0502508 | 0 |
| static:0.25:64:5.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.5364273e+19 |
| static:0.25:64:5.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -2.4586252e+34 | -2.4586252e+34 | 2.7670116e+19 |
| static:0.25:64:5.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.5933688e+34 | 1.5933688e+34 | 2.305843e+18 |
| static:0.25:64:5.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9913228e-09 | -2.9913228e-09 | 7.8582158e-24 |
| static:0.25:64:5.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:0.25:64:5.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0564062e-16 | 1.0564062e-16 | 7.395571e-32 |
| tide:0.25:64:5.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 6.5479335e+08 | 6.5479335e+08 | 1.1920929e-07 |
| tide:0.25:64:5.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 1.378066e+09 | 1.378066e+09 | 0 |
| radial:0.25:64:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.976978e-05 | 2.976978e-05 | 1.533875e-16 |
| radial:0.25:64:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 3.8926099e-05 | 3.8926099e-05 | 6.7796517e-17 |
| radial:0.25:64:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.8196931e-05 | 2.8196931e-05 | 2.2722506e-16 |
| radial:0.25:64:anec | [MT](https://doi.org/10.1119/1.15620) | pass | -1.3498838e+40 | -1.3498838e+40 | 4.3308317e+29 |
| chronology:0.25:64:loop_threshold | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | 1.0000313 | 1.0000313 | 2.220446e-16 |
| chronology:0.25:64:positive_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099968734 | -0.099968734 | 2.220446e-16 |
| chronology:0.25:64:negative_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099968734 | -0.099968734 | 2.220446e-16 |
| static:0.25:128:0.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1000 | 1000 | 0 |
| static:0.25:128:0.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| static:0.25:128:0.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1.2840254 | 1.2840254 | 0 |
| static:0.25:128:0.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.25:128:0.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.25:128:0.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 3.6115904e+36 | 3.6115904e+36 | 0 |
| static:0.25:128:0.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -1.5e-06 | -1.5e-06 | 0 |
| static:0.25:128:0.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:0.25:128:0.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.225e-11 | 1.225e-11 | 0 |
| tide:0.25:128:0.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 4.4937759e+10 | 4.4937759e+10 | 0 |
| tide:0.25:128:0.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 1.5429609e+11 | 1.5429609e+11 | 6.1035156e-05 |
| static:0.25:128:2.5:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2692.5824 | 2692.5824 | 0 |
| static:0.25:128:2.5:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1647.2311 | 1647.2311 | 0 |
| static:0.25:128:2.5:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0972946 | 1.0972946 | 0 |
| static:0.25:128:2.5:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 5.5340232e+19 |
| static:0.25:128:2.5:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -1.9794054e+35 | -1.9794054e+35 | 7.3786976e+19 |
| static:0.25:128:2.5:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.4120716e+35 | 1.4120716e+35 | 1.8446744e+19 |
| static:0.25:128:2.5:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.6567197e-08 | -3.6567197e-08 | 1.9852335e-23 |
| static:0.25:128:2.5:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 2.646978e-23 |
| static:0.25:128:2.5:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 7.1398731e-15 | 7.1398731e-15 | 3.1554436e-30 |
| tide:0.25:128:2.5:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 3.8356948e+09 | 3.8356948e+09 | 2.3841858e-06 |
| tide:0.25:128:2.5:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 1.033242e+10 | 1.033242e+10 | 3.8146973e-06 |
| static:0.25:128:5.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 5099.0195 | 5099.0195 | 0 |
| static:0.25:128:5.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2312.4383 | 2312.4383 | 0 |
| static:0.25:128:5.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0502508 | 1.0502508 | 0 |
| static:0.25:128:5.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.5364273e+19 |
| static:0.25:128:5.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -2.4586252e+34 | -2.4586252e+34 | 2.7670116e+19 |
| static:0.25:128:5.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.5933688e+34 | 1.5933688e+34 | 2.305843e+18 |
| static:0.25:128:5.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9913228e-09 | -2.9913228e-09 | 7.8582158e-24 |
| static:0.25:128:5.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:0.25:128:5.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0564062e-16 | 1.0564062e-16 | 7.395571e-32 |
| tide:0.25:128:5.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 6.5479335e+08 | 6.5479335e+08 | 1.1920929e-07 |
| tide:0.25:128:5.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 1.378066e+09 | 1.378066e+09 | 0 |
| radial:0.25:128:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.976978e-05 | 2.976978e-05 | 9.564696e-18 |
| radial:0.25:128:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 3.8926099e-05 | 3.8926099e-05 | 4.2622698e-18 |
| radial:0.25:128:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.8196931e-05 | 2.8196931e-05 | 1.419966e-17 |
| radial:0.25:128:anec | [MT](https://doi.org/10.1119/1.15620) | pass | -1.3498838e+40 | -1.3498838e+40 | 2.7067849e+28 |
| chronology:0.25:128:loop_threshold | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | 1.0000313 | 1.0000313 | 0 |
| chronology:0.25:128:positive_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099968734 | -0.099968734 | 0 |
| chronology:0.25:128:negative_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099968734 | -0.099968734 | 0 |
| static:0.25:256:0.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1000 | 1000 | 0 |
| static:0.25:256:0.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 0 | 0 | 0 |
| static:0.25:256:0.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1.2840254 | 1.2840254 | 0 |
| static:0.25:256:0.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.25:256:0.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| static:0.25:256:0.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 3.6115904e+36 | 3.6115904e+36 | 0 |
| static:0.25:256:0.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -1.5e-06 | -1.5e-06 | 0 |
| static:0.25:256:0.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2e-06 | -2e-06 | 0 |
| static:0.25:256:0.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.225e-11 | 1.225e-11 | 0 |
| tide:0.25:256:0.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 4.4937759e+10 | 4.4937759e+10 | 0 |
| tide:0.25:256:0.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 1.5429609e+11 | 1.5429609e+11 | 6.1035156e-05 |
| static:0.25:256:2.5:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2692.5824 | 2692.5824 | 0 |
| static:0.25:256:2.5:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 1647.2311 | 1647.2311 | 0 |
| static:0.25:256:2.5:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0972946 | 1.0972946 | 0 |
| static:0.25:256:2.5:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -9.1613867e+34 | -9.1613867e+34 | 5.5340232e+19 |
| static:0.25:256:2.5:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -1.9794054e+35 | -1.9794054e+35 | 7.3786976e+19 |
| static:0.25:256:2.5:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.4120716e+35 | 1.4120716e+35 | 1.8446744e+19 |
| static:0.25:256:2.5:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.6567197e-08 | -3.6567197e-08 | 1.9852335e-23 |
| static:0.25:256:2.5:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -3.8049941e-08 | -3.8049941e-08 | 2.646978e-23 |
| static:0.25:256:2.5:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 7.1398731e-15 | 7.1398731e-15 | 3.1554436e-30 |
| tide:0.25:256:2.5:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 3.8356948e+09 | 3.8356948e+09 | 2.3841858e-06 |
| tide:0.25:256:2.5:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 1.033242e+10 | 1.033242e+10 | 3.8146973e-06 |
| static:0.25:256:5.0:areal_radius_m | [MT](https://doi.org/10.1119/1.15620) | pass | 5099.0195 | 5099.0195 | 0 |
| static:0.25:256:5.0:embedding_m | [MT](https://doi.org/10.1119/1.15620) | pass | 2312.4383 | 2312.4383 | 0 |
| static:0.25:256:5.0:lapse | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0502508 | 1.0502508 | 0 |
| static:0.25:256:5.0:rho_J_m3 | [MT](https://doi.org/10.1119/1.15620) | pass | -7.1234525e+33 | -7.1234525e+33 | 2.5364273e+19 |
| static:0.25:256:5.0:pr_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | -2.4586252e+34 | -2.4586252e+34 | 2.7670116e+19 |
| static:0.25:256:5.0:pt_Pa | [MT](https://doi.org/10.1119/1.15620) | pass | 1.5933688e+34 | 1.5933688e+34 | 2.305843e+18 |
| static:0.25:256:5.0:ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9913228e-09 | -2.9913228e-09 | 7.8582158e-24 |
| static:0.25:256:5.0:spatial_ricci_m-2 | [MT](https://doi.org/10.1119/1.15620) | pass | -2.9585799e-09 | -2.9585799e-09 | 1.0753348e-23 |
| static:0.25:256:5.0:kretschmann_m-4 | [MT](https://doi.org/10.1119/1.15620) | pass | 1.0564062e-16 | 1.0564062e-16 | 7.395571e-32 |
| tide:0.25:256:5.0:radial | [MT](https://doi.org/10.1119/1.15620) | pass | 6.5479335e+08 | 6.5479335e+08 | 1.1920929e-07 |
| tide:0.25:256:5.0:lateral | [MT](https://doi.org/10.1119/1.15620) | pass | 1.378066e+09 | 1.378066e+09 | 0 |
| radial:0.25:256:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.976978e-05 | 2.976978e-05 | 5.8275867e-19 |
| radial:0.25:256:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 3.8926099e-05 | 3.8926099e-05 | 3.0493186e-19 |
| radial:0.25:256:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 2.8196931e-05 | 2.8196931e-05 | 8.9785492e-19 |
| radial:0.25:256:anec | [MT](https://doi.org/10.1119/1.15620) | pass | -1.3498838e+40 | -1.3498838e+40 | 1.6876604e+27 |
| chronology:0.25:256:loop_threshold | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | 1.0000313 | 1.0000313 | 0 |
| chronology:0.25:256:positive_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099968734 | -0.099968734 | 0 |
| chronology:0.25:256:negative_offset_margin | [MTY](https://doi.org/10.1103/PhysRevLett.61.1446) | pass | -0.099968734 | -0.099968734 | 0 |
| radial-order:-0.25:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4 | 3.9994436 | 0.00055635921 |
| radial-order:-0.25:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4 | 4.0039417 | 0.0039416725 |
| radial-order:-0.25:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4 | 4.0012694 | 0.0012694194 |
| radial-order:-0.25:anec | [MT](https://doi.org/10.1119/1.15620) | pass | 4 | 3.9968718 | 0.0031281616 |
| radial-order:0.25:light_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4 | 4.001122 | 0.0011219923 |
| radial-order:0.25:massive_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4 | 4.0049323 | 0.0049322955 |
| radial-order:0.25:proper_s | [MT](https://doi.org/10.1119/1.15620) | pass | 4 | 4.0013315 | 0.0013314714 |
| radial-order:0.25:anec | [MT](https://doi.org/10.1119/1.15620) | pass | 4 | 3.9997595 | 0.00024053794 |
| radial:roundoff:64 | [MT](https://doi.org/10.1119/1.15620) | pass | 3.335641e-05 | 3.335641e-05 | 2.7105054e-20 |
| radial:roundoff:128 | [MT](https://doi.org/10.1119/1.15620) | pass | 3.335641e-05 | 3.335641e-05 | 2.3039296e-19 |
| radial:roundoff:256 | [MT](https://doi.org/10.1119/1.15620) | pass | 3.335641e-05 | 3.335641e-05 | 3.3203692e-19 |
| linear:lambda:8.0:128 | [GGS-I](https://arxiv.org/abs/0806.0608) | pass | -1.3970524 | -1.3984724 | 0.0014199257 |
| linear:lambda:8.0:256 | [GGS-I](https://arxiv.org/abs/0806.0608) | pass | -1.3970524 | -1.3974062 | 0.00035380177 |
| linear:lambda:8.0:512 | [GGS-I](https://arxiv.org/abs/0806.0608) | pass | -1.3970524 | -1.3971408 | 8.8329521e-05 |
| linear:lambda:8.0:1024 | [GGS-I](https://arxiv.org/abs/0806.0608) | pass | -1.3970524 | -1.3970745 | 2.2027099e-05 |
| linear:lambda:16.0:2048 | [GGS-I](https://arxiv.org/abs/0806.0608) | pass | -1.3970524 | -1.3970745 | 2.2095044e-05 |
| linear:lambda:32.0:4096 | [GGS-I](https://arxiv.org/abs/0806.0608) | pass | -1.3970524 | -1.3970745 | 2.2095044e-05 |
| linear:published-time | [GGS-I](https://arxiv.org/abs/0806.0608) | pass | 0.846 | 0.84603867 | 3.8667461e-05 |
| linear:order | [GGS-I](https://arxiv.org/abs/0806.0608) | pass | 2 | 2.0014276 | 0.0014275647 |
| linear:dirichlet-boundary | [GGS-I](https://arxiv.org/abs/0806.0608) | pass | 0 | 6.7945166e-08 | 6.7945166e-08 |
| expansion:0.0:scale | Independent derivation | pass | 1 | 1 | 0 |
| expansion:0.0:radius_m | Independent derivation | pass | 1000 | 1000 | 0 |
| expansion:0.0:H_s-1 | Independent derivation | pass | 0.01 | 0.01 | 0 |
| expansion:0.0:ghost_J_m3 | Independent derivation | pass | -4.8154539e+36 | -4.8154539e+36 | 0 |
| expansion:0.0:dust_J_m3 | Independent derivation | pass | 1.6073745e+22 | 1.6073745e+22 | 0 |
| expansion:12.5:scale | Independent derivation | pass | 1.1213876 | 1.1213876 | 0 |
| expansion:12.5:radius_m | Independent derivation | pass | 1121.3876 | 1121.3876 | 0 |
| expansion:12.5:H_s-1 | Independent derivation | pass | 0.0084210526 | 0.0084210526 | 0 |
| expansion:12.5:ghost_J_m3 | Independent derivation | pass | -3.829356e+36 | -3.829356e+36 | 0 |
| expansion:12.5:dust_J_m3 | Independent derivation | pass | 1.1398556e+22 | 1.1398556e+22 | 2097152 |
| expansion:25.0:scale | Independent derivation | pass | 1.2365219 | 1.2365219 | 2.220446e-16 |
| expansion:25.0:radius_m | Independent derivation | pass | 1236.5219 | 1236.5219 | 2.2737368e-13 |
| expansion:25.0:H_s-1 | Independent derivation | pass | 0.0072727273 | 0.0072727273 | 1.7347235e-18 |
| expansion:25.0:ghost_J_m3 | Independent derivation | pass | -3.1494421e+36 | -3.1494421e+36 | 2.3611832e+21 |
| expansion:25.0:dust_J_m3 | Independent derivation | pass | 8.5018156e+21 | 8.5018156e+21 | 2097152 |
| expansion:37.5:scale | Independent derivation | pass | 1.3465217 | 1.3465217 | 0 |
| expansion:37.5:radius_m | Independent derivation | pass | 1346.5217 | 1346.5217 | 0 |
| expansion:37.5:H_s-1 | Independent derivation | pass | 0.0064 | 0.0064 | 8.6736174e-19 |
| expansion:37.5:ghost_J_m3 | Independent derivation | pass | -2.6558927e+36 | -2.6558927e+36 | 2.9514791e+20 |
| expansion:37.5:dust_J_m3 | Independent derivation | pass | 6.583806e+21 | 6.583806e+21 | 0 |
| expansion:50.0:scale | Independent derivation | pass | 1.4521964 | 1.4521964 | 0 |
| expansion:50.0:radius_m | Independent derivation | pass | 1452.1964 | 1452.1964 | 0 |
| expansion:50.0:H_s-1 | Independent derivation | pass | 0.0057142857 | 0.0057142857 | 0 |
| expansion:50.0:ghost_J_m3 | Independent derivation | pass | -2.2834237e+36 | -2.2834237e+36 | 5.9029581e+20 |
| expansion:50.0:dust_J_m3 | Independent derivation | pass | 5.2485698e+21 | 5.2485698e+21 | 0 |
| expansion:62.5:scale | Independent derivation | pass | 1.5541555 | 1.5541555 | 2.220446e-16 |
| expansion:62.5:radius_m | Independent derivation | pass | 1554.1555 | 1554.1555 | 2.2737368e-13 |
| expansion:62.5:H_s-1 | Independent derivation | pass | 0.0051612903 | 0.0051612903 | 8.6736174e-19 |
| expansion:62.5:ghost_J_m3 | Independent derivation | pass | -1.9936471e+36 | -1.9936471e+36 | 2.9514791e+20 |
| expansion:62.5:dust_J_m3 | Independent derivation | pass | 4.2818717e+21 | 4.2818717e+21 | 1048576 |
| expansion:75.0:scale | Independent derivation | pass | 1.6528723 | 1.6528723 | 0 |
| expansion:75.0:radius_m | Independent derivation | pass | 1652.8723 | 1652.8723 | 0 |
| expansion:75.0:H_s-1 | Independent derivation | pass | 0.0047058824 | 0.0047058824 | 0 |
| expansion:75.0:ghost_J_m3 | Independent derivation | pass | -1.7626198e+36 | -1.7626198e+36 | 2.9514791e+20 |
| expansion:75.0:dust_J_m3 | Independent derivation | pass | 3.5595837e+21 | 3.5595837e+21 | 1048576 |
| expansion:87.5:scale | Independent derivation | pass | 1.7487236 | 1.7487236 | 0 |
| expansion:87.5:radius_m | Independent derivation | pass | 1748.7236 | 1748.7236 | 0 |
| expansion:87.5:H_s-1 | Independent derivation | pass | 0.0043243243 | 0.0043243243 | 0 |
| expansion:87.5:ghost_J_m3 | Independent derivation | pass | -1.5746894e+36 | -1.5746894e+36 | 5.9029581e+20 |
| expansion:87.5:dust_J_m3 | Independent derivation | pass | 3.0057551e+21 | 3.0057551e+21 | 524288 |
| expansion:100.0:scale | Independent derivation | pass | 1.8420157 | 1.8420157 | 0 |
| expansion:100.0:radius_m | Independent derivation | pass | 1842.0157 | 1842.0157 | 0 |
| expansion:100.0:H_s-1 | Independent derivation | pass | 0.004 | 0.004 | 8.6736174e-19 |
| expansion:100.0:ghost_J_m3 | Independent derivation | pass | -1.4192227e+36 | -1.4192227e+36 | 0 |
| expansion:100.0:dust_J_m3 | Independent derivation | pass | 2.5717992e+21 | 2.5717992e+21 | 524288 |
| lens:0.75:5.0:1e-06:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.5693075 | 2.5693075 | 6.9558848e-10 |
| lens:0.75:5.0:1e-06:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 11.07339 | 11.07339 | 2.3817393e-10 |
| lens:0.75:5.0:1e-06:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.0743807e-10 | 2.0743807e-10 |
| lens:1.5:5.0:1e-06:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.0182091 | 3.0182091 | 3.7631853e-10 |
| lens:1.5:5.0:1e-06:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 10.840449 | 10.840449 | 2.3176465e-09 |
| lens:1.5:5.0:1e-06:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.2002522e-10 | 2.2002522e-10 |
| lens:1.5:5.0:1e-06:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 9.603629e-11 |
| lens:0.75:5.0:1e-08:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.5693075 | 2.5693075 | 6.9558848e-10 |
| lens:0.75:5.0:1e-08:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 11.07339 | 11.07339 | 2.3817393e-10 |
| lens:0.75:5.0:1e-08:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.0743807e-10 | 2.0743807e-10 |
| lens:1.5:5.0:1e-08:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.0182091 | 3.0182091 | 3.7631853e-10 |
| lens:1.5:5.0:1e-08:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 10.840449 | 10.840449 | 2.3176465e-09 |
| lens:1.5:5.0:1e-08:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.2002522e-10 | 2.2002522e-10 |
| lens:1.5:5.0:1e-08:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 9.603629e-11 |
| lens:0.75:5.0:1e-10:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.5693075 | 2.5693075 | 6.9558848e-10 |
| lens:0.75:5.0:1e-10:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 11.07339 | 11.07339 | 2.3817393e-10 |
| lens:0.75:5.0:1e-10:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.0743807e-10 | 2.0743807e-10 |
| lens:1.5:5.0:1e-10:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.0182091 | 3.0182091 | 3.7631853e-10 |
| lens:1.5:5.0:1e-10:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 10.840449 | 10.840449 | 2.3176465e-09 |
| lens:1.5:5.0:1e-10:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.2002522e-10 | 2.2002522e-10 |
| lens:1.5:5.0:1e-10:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 9.603629e-11 |
| lens:0.75:5.0:1e-12:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.5693075 | 2.5693075 | 8.1111118e-11 |
| lens:0.75:5.0:1e-12:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 11.07339 | 11.07339 | 1.0140511e-10 |
| lens:0.75:5.0:1e-12:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 3.0361713e-11 | 3.0361713e-11 |
| lens:1.5:5.0:1e-12:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.0182091 | 3.0182091 | 2.0297097e-11 |
| lens:1.5:5.0:1e-12:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 10.840449 | 10.840449 | 1.3399593e-10 |
| lens:1.5:5.0:1e-12:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 3.9949821e-11 | 3.9949821e-11 |
| lens:1.5:5.0:1e-12:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 3.0627945e-11 |
| lens:0.75:10.0:1e-06:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.7168424 | 2.7168424 | 6.93408e-10 |
| lens:0.75:10.0:1e-06:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 21.128893 | 21.128893 | 2.9532998e-10 |
| lens:0.75:10.0:1e-06:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.0870239e-10 | 2.0870239e-10 |
| lens:1.5:10.0:1e-06:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.3192061 | 3.3192061 | 3.7777603e-10 |
| lens:1.5:10.0:1e-06:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 21.069171 | 21.069171 | 2.3614746e-09 |
| lens:1.5:10.0:1e-06:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.191699e-10 | 2.191699e-10 |
| lens:1.5:10.0:1e-06:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 9.5018216e-11 |
| lens:0.75:10.0:1e-08:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.7168424 | 2.7168424 | 6.93408e-10 |
| lens:0.75:10.0:1e-08:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 21.128893 | 21.128893 | 2.9532998e-10 |
| lens:0.75:10.0:1e-08:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.0870239e-10 | 2.0870239e-10 |
| lens:1.5:10.0:1e-08:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.3192061 | 3.3192061 | 3.7777603e-10 |
| lens:1.5:10.0:1e-08:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 21.069171 | 21.069171 | 2.3614746e-09 |
| lens:1.5:10.0:1e-08:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.191699e-10 | 2.191699e-10 |
| lens:1.5:10.0:1e-08:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 9.5018216e-11 |
| lens:0.75:10.0:1e-10:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.7168424 | 2.7168424 | 6.93408e-10 |
| lens:0.75:10.0:1e-10:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 21.128893 | 21.128893 | 2.9532998e-10 |
| lens:0.75:10.0:1e-10:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.0870239e-10 | 2.0870239e-10 |
| lens:1.5:10.0:1e-10:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.3192061 | 3.3192061 | 3.7777603e-10 |
| lens:1.5:10.0:1e-10:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 21.069171 | 21.069171 | 2.3614746e-09 |
| lens:1.5:10.0:1e-10:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.191699e-10 | 2.191699e-10 |
| lens:1.5:10.0:1e-10:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 9.5018216e-11 |
| lens:0.75:10.0:1e-12:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.7168424 | 2.7168424 | 8.1326057e-11 |
| lens:0.75:10.0:1e-12:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 21.128893 | 21.128893 | 1.2244783e-10 |
| lens:0.75:10.0:1e-12:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 3.0514369e-11 | 3.0514369e-11 |
| lens:1.5:10.0:1e-12:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.3192061 | 3.3192061 | 2.0754065e-11 |
| lens:1.5:10.0:1e-12:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 21.069171 | 21.069171 | 1.3322321e-10 |
| lens:1.5:10.0:1e-12:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 3.9367287e-11 | 3.9367287e-11 |
| lens:1.5:10.0:1e-12:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 3.0206726e-11 |
| lens:0.75:20.0:1e-06:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.7915295 | 2.7915295 | 6.8728889e-10 |
| lens:0.75:20.0:1e-06:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 41.156924 | 41.156924 | 4.0968473e-10 |
| lens:0.75:20.0:1e-06:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.0853952e-10 | 2.0853952e-10 |
| lens:1.5:20.0:1e-06:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.4693192 | 3.4693192 | 3.7846615e-10 |
| lens:1.5:20.0:1e-06:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 41.182126 | 41.182126 | 2.4463063e-09 |
| lens:1.5:20.0:1e-06:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.1887037e-10 | 2.1887037e-10 |
| lens:1.5:20.0:1e-06:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 9.4787511e-11 |
| lens:0.75:20.0:1e-08:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.7915295 | 2.7915295 | 6.8728889e-10 |
| lens:0.75:20.0:1e-08:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 41.156924 | 41.156924 | 4.0968473e-10 |
| lens:0.75:20.0:1e-08:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.0853952e-10 | 2.0853952e-10 |
| lens:1.5:20.0:1e-08:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.4693192 | 3.4693192 | 3.7846615e-10 |
| lens:1.5:20.0:1e-08:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 41.182126 | 41.182126 | 2.4463063e-09 |
| lens:1.5:20.0:1e-08:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.1887037e-10 | 2.1887037e-10 |
| lens:1.5:20.0:1e-08:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 9.4787511e-11 |
| lens:0.75:20.0:1e-10:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.7915295 | 2.7915295 | 6.8728889e-10 |
| lens:0.75:20.0:1e-10:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 41.156924 | 41.156924 | 4.0968473e-10 |
| lens:0.75:20.0:1e-10:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.0853952e-10 | 2.0853952e-10 |
| lens:1.5:20.0:1e-10:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.4693192 | 3.4693192 | 3.7846615e-10 |
| lens:1.5:20.0:1e-10:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 41.182126 | 41.182126 | 2.4463063e-09 |
| lens:1.5:20.0:1e-10:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 2.1887037e-10 | 2.1887037e-10 |
| lens:1.5:20.0:1e-10:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 9.4787511e-11 |
| lens:0.75:20.0:1e-12:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 2.7915295 | 2.7915295 | 7.4476869e-11 |
| lens:0.75:20.0:1e-12:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 41.156924 | 41.156924 | 1.5386803e-10 |
| lens:0.75:20.0:1e-12:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 3.0265901e-11 | 3.0265901e-11 |
| lens:1.5:20.0:1e-12:angle_rad | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 3.4693192 | 3.4693192 | 2.1059599e-11 |
| lens:1.5:20.0:1e-12:time_r0_c | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 41.182126 | 41.182126 | 1.3638868e-10 |
| lens:1.5:20.0:1e-12:mass_shell | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | 0 | 3.9518389e-11 | 3.9518389e-11 |
| lens:1.5:20.0:1e-12:turn | [Perlick](https://arxiv.org/abs/gr-qc/0307072) | pass | -1.118034 | -1.118034 | 3.0321745e-11 |
| lens:asymptotic-deflection | [NA](https://arxiv.org/abs/1204.3710) | pass | 0.47774234 | 0.47774234 | 2.1061819e-11 |
| casimir:slice_energy_J | [Casimir](https://doi.org/10.1103/PhysRev.184.1272) | pass | -1.0113666e+38 | -1.0113666e+38 | 0 |
| casimir:throat_nec_J_m3 | [Casimir](https://doi.org/10.1103/PhysRev.184.1272) | pass | -3.402859e+55 | -3.402859e+55 | 5.4445179e+39 |
| casimir:plate_nec_J_m3 | [Casimir](https://doi.org/10.1103/PhysRev.184.1272) | pass | -17.33501 | -17.33501 | 7.1054274e-15 |
| casimir:matching_gap_m | [Casimir](https://doi.org/10.1103/PhysRev.184.1272) | pass | 2.6715914e-21 | 2.6715914e-21 | 0 |
| magnetic:q | [MMP](https://arxiv.org/abs/1807.04726) | pass | 5.5711912e+27 | 5.5711912e+27 | 0 |
| magnetic:binding_energy_J | [MMP](https://arxiv.org/abs/1807.04726) | pass | -6.6502489e-24 | -6.6502489e-24 | 1.4693679e-39 |
| magnetic:light_time_s | [MMP](https://arxiv.org/abs/1807.04726) | pass | 1.7346674e+16 | 1.7346674e+16 | 6 |
| magnetic:pair_rest_energy_J | [MMP](https://arxiv.org/abs/1807.04726) | pass | 1.2877119e+38 | 1.2877119e+38 | 1.8889466e+22 |
| magnetic:photon_energy_J | [MMP](https://arxiv.org/abs/1807.04726) | pass | 1.8669604e-19 | 1.8669604e-19 | 2.4074124e-35 |
| maxwell:archive:0.0:1 | [Maxwell](https://arxiv.org/abs/1004.1284) | pass | 2.5002884e-05 | 2.5002884e-05 | 8.7316832e-15 |
| maxwell:order:0.0:1 | [Maxwell](https://arxiv.org/abs/1004.1284) | pass | 2 | 1.999872 | 0.00012804602 |
| maxwell:archive:-0.25:1 | [Maxwell](https://arxiv.org/abs/1004.1284) | pass | 3.9236095e-08 | 3.9236095e-08 | 6.3708081e-17 |
| maxwell:order:-0.25:1 | [Maxwell](https://arxiv.org/abs/1004.1284) | pass | 2 | 1.999732 | 0.00026803156 |
| maxwell:archive:0.25:1 | [Maxwell](https://arxiv.org/abs/1004.1284) | pass | 0.0015758117 | 0.0015758117 | 1.458408e-13 |
| maxwell:order:0.25:1 | [Maxwell](https://arxiv.org/abs/1004.1284) | pass | 2 | 1.999929 | 7.100754e-05 |
| maxwell:archive:0.0:5 | [Maxwell](https://arxiv.org/abs/1004.1284) | pass | 0.99999995 | 0.99999995 | 2.5313085e-14 |
| maxwell:order:0.0:5 | [Maxwell](https://arxiv.org/abs/1004.1284) | pass | 2 | 1.9997152 | 0.00028477535 |
| maxwell:mode5-reflection-order | [Maxwell](https://arxiv.org/abs/1004.1284) | fail | 2 | 2.3090842 | 0.3090842 |
| maxwell:mode5-archive-transmission | [Maxwell](https://arxiv.org/abs/1004.1284) | pass | 4.5394561e-08 | 4.5394561e-08 | 5.1018449e-18 |
| maxwell:bound:1000000 | [Visser](https://arxiv.org/abs/0901.0944) | pass | 1.315731e-14 | 1.3157311e-14 | 5.9258845e-22 |
| maxwell:bound:1000000000 | [Visser](https://arxiv.org/abs/0901.0944) | pass | 1.3157307e-26 | 1.3157308e-26 | 6.110119e-34 |
| schwarzschild:700000000.0:1500000000.0:532 | Independent derivation | pass | 7.5078498e-06 | 7.5078498e-06 | 8.4703295e-22 |
| schwarzschild:700000000.0:1500000000.0:1064 | Independent derivation | pass | 7.5078498e-06 | 7.5078498e-06 | 8.4703295e-22 |
| schwarzschild:700000000.0:1500000000.0:1550 | Independent derivation | pass | 7.5078498e-06 | 7.5078498e-06 | 8.4703295e-22 |
| schwarzschild:700000000.0:150000000000.0:532 | Independent derivation | pass | 5.2873316e-05 | 5.2873316e-05 | 1.3552527e-20 |
| schwarzschild:700000000.0:150000000000.0:1064 | Independent derivation | pass | 5.2873316e-05 | 5.2873316e-05 | 1.3552527e-20 |
| schwarzschild:700000000.0:150000000000.0:1550 | Independent derivation | pass | 5.2873316e-05 | 5.2873316e-05 | 1.3552527e-20 |
| schwarzschild:150000000000.0:300000000000.0:532 | Independent derivation | pass | 6.8281802e-06 | 6.8281802e-06 | 1.6940659e-21 |
| schwarzschild:150000000000.0:300000000000.0:1064 | Independent derivation | pass | 6.8281802e-06 | 6.8281802e-06 | 1.6940659e-21 |
| schwarzschild:150000000000.0:300000000000.0:1550 | Independent derivation | pass | 6.8281802e-06 | 6.8281802e-06 | 1.6940659e-21 |
| flat-wave:0.005 | Independent derivation | pass | 1.6678205e-11 | 1.6678205e-11 | 0 |
| flat-wave-power:0.005 | Independent derivation | pass | 1 | 1 | 0 |
| flat-wave:5.0 | Independent derivation | pass | 1.6678205e-08 | 1.6678205e-08 | 0 |
| flat-wave-power:5.0 | Independent derivation | pass | 1 | 1 | 0 |
| unsupported:full-magneticbackreaction | Independent derivation | inconclusive | — | — | — |
| unsupported:em-backreaction | Independent derivation | inconclusive | — | — | — |
| unsupported:physical-ctc | Independent derivation | inconclusive | — | — | — |
| unsupported:physical-realizability | Independent derivation | inconclusive | — | — | — |
| nonlinear:trusted:static:256:0.0:0.25:None | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:static:512:0.0:0.25:None | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:static:1024:0.0:0.25:None | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:static:2048:0.0:0.25:None | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:boundary:3072:0.0:0.25:None | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:temporal:512:0.005:0.25:None | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:temporal:512:0.005:0.125:None | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:temporal:512:0.005:0.0625:None | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:pulse:256:0.0:0.25:gradient | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:pulse:256:0.0:0.25:kinetic | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:pulse:512:0.0:0.25:gradient | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:pulse:512:0.0:0.25:kinetic | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:pulse:1024:0.0:0.25:gradient | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:pulse:1024:0.0:0.25:kinetic | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:signed_compact:1024:-0.005:0.25:None | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:trusted:signed_compact:1024:0.005:0.25:None | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:static:256 | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 1 | 0.99968948 | 0.00031051575 |
| nonlinear:static:512 | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 1 | 0.99992237 | 7.7628234e-05 |
| nonlinear:static:1024 | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 1 | 0.99998059 | 1.9407017e-05 |
| nonlinear:static:2048 | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 1 | 0.99999515 | 4.8517515e-06 |
| nonlinear:spatial:min-radius | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 2 | 2.0000039 | 3.9070557e-06 |
| nonlinear:spatial:H | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 2 | 1.9994972 | 0.00050275295 |
| nonlinear:spatial:M | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 2 | 1.9978598 | 0.0021401551 |
| nonlinear:temporal:radius | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 4 | 3.9973813 | 0.0026186615 |
| nonlinear:boundary | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | 0 | 0 |
| pulse:gradient:256:current | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | -2.2754129e-05 | 2.2754129e-05 |
| pulse:gradient:512:current | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | -7.6868816e-06 | 7.6868816e-06 |
| pulse:gradient:1024:current | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | -2.3811118e-06 | 2.3811118e-06 |
| pulse:gradient:independent-adm-H | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | 5.8748962e-05 | 5.8748962e-05 |
| pulse:gradient:independent-adm-M | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | 3.0330724e-05 | 3.0330724e-05 |
| pulse:gradient:ghost-current | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | 1.4824031e-07 | 1.4824031e-07 |
| pulse:gradient:H:order | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 2 | 2.0286604 | 0.028660366 |
| pulse:gradient:M:order | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 2 | 1.9338708 | 0.066129157 |
| pulse:kinetic:256:current | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | 0.00029879215 | 0.00029879215 |
| pulse:kinetic:512:current | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | 7.0356887e-05 | 7.0356887e-05 |
| pulse:kinetic:1024:current | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | 1.293291e-05 | 1.293291e-05 |
| pulse:kinetic:independent-adm-H | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | 6.0875905e-05 | 6.0875905e-05 |
| pulse:kinetic:independent-adm-M | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | 1.8835453e-05 | 1.8835453e-05 |
| pulse:kinetic:ghost-current | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 0 | 2.7153255e-08 | 2.7153255e-08 |
| pulse:kinetic:H:order | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 2 | 1.9981243 | 0.001875679 |
| pulse:kinetic:M:order | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | 2 | 1.9940185 | 0.0059815107 |
| nonlinear:constraint-guard | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:late-constraint-guard | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:compact:-0.005 | [GGS-II](https://arxiv.org/abs/0806.1370) | inconclusive | — | 1.073239 | — |
| nonlinear:compact:0.005 | [GGS-II](https://arxiv.org/abs/0806.1370) | inconclusive | — | 0.90151468 | — |
| nonlinear:static-assessment | [GGS-II](https://arxiv.org/abs/0806.1370) | pass | — | — | — |
| nonlinear:asymptotic-fate | [GGS-II](https://arxiv.org/abs/0806.1370) | inconclusive | — | — | — |

## Discrepancies and scope

- **maxwell:mode5-reflection-order** (fail). Retained diagnostic. The small differences of nearly unit reflection are contaminated by numerical cancellation. Direct T is reported separately.
- **unsupported:full-magneticbackreaction** (inconclusive). No four-dimensional matched geometry, quantum-state evolution or loaded throat is solved.
- **unsupported:em-backreaction** (inconclusive). Archives use a test field on fixed geometry; no coupled Einstein–Maxwell solve.
- **unsupported:physical-ctc** (inconclusive). Prescribed delays cannot establish chronology violation in a dynamically formed spacetime.
- **unsupported:physical-realizability** (inconclusive). No calculation establishes a laboratory source or physical wormhole.
- **nonlinear:compact:-0.005** (inconclusive). Compact additive initial bump and conformal λ=0 differ from the paper; this is not a reproduction of nonlinear collapse or expansion.
- **nonlinear:compact:0.005** (inconclusive). Compact additive initial bump and conformal λ=0 differ from the paper; this is not a reproduction of nonlinear collapse or expansion.
- **nonlinear:asymptotic-fate** (inconclusive). No independently reproduced apparent/event-horizon history or late asymptotic geometry on the validated branch.

## Plots

- [Homogeneous expansion vs independent Friedmann solution](analytical-comparison.svg)
- [Null geodesic error against independent quadrature](integration-tolerance.svg)
- [Einstein–scalar boundary placement sensitivity](boundary-sensitivity.svg)
- [Hamiltonian and momentum constraints](constraint-evolution.svg)
- [Positive scalar disturbances vs matched control](perturbed-control.svg)
- [Observed orders across successive grid triplets](convergence-order.svg)
