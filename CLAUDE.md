# AliveCor KardioMobile app reverse engineering

Create Rust bluetooth app to intercept KardioMobile 6L bluetooth ECG EKG data.

[AliveCor KaridaMobile iOS app](https://apps.apple.com/us/app/kardia/id579769143)

Init:

```sh
mkdir -p github.com/alivecor && cd $_
git clone https://github.com/alivecor/ATCpy.git
git clone https://github.com/alivecor/atc2json.git
```

https://www.edfplus.info/

https://www.edfplus.info/specs/edfplus.html

https://www.alivetec.com/pages/research-tools

## ATCpy

- [AliveCor ATCpy](https://github.com/alivecor/ATCpy)
- ATCpy provides utilities for reading and writing ATC files in Python.

### atc:atc_reader

Reads and parses an ATC file.

```py
import atc_reader
from atc_reader import ATCReader

reader = ATCReader('path_to_file.atc')
if reader.status() == atc_reader.READ_SUCCESS:
    leadI = atc_reader.get_ecg_samples(1)
    # ...
else:
    # handle error.
```

### atc:atc_writer

Writes ECG data to an ATC file.

```py
from atc_writer import ATCWriter

with ATCWriter('path_to_file.atc') as writer:
    writer.write_header(...)
    writer.write_ecg_samples(...)
    ...
```

## ATC2JSON

- [AliceCor ATC2JSON](https://github.com/alivecor/atc2json)
- Convert from AliveCor ATC file format to JSON format

## pyatc

- [pyATC](https://libraries.io/pypi/pyATC)
- Python tools for working with proprietary Alivecor ATC files in both python 2 and python 3.
- Supports reading and writing ATC files, reading from and writing to JSON and exporting to EDF (not plus) format.
- Keywords: ATC, alivecor, edf, json
