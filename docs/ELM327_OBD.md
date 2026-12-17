# Standard OBD-II and ELM327 support

## Implemented software path

`oae-elm327` discovers serial ports, opens a selected port at a configured baud rate, initializes an ELM327-compatible adapter, and sends standard OBD-II request/response commands. It disables echo/line feeds/spaces/headers, selects automatic protocol detection and enables ELM automatic CAN formatting (including adapter-side ISO-TP handling).

The GUI exposes serial-port discovery and live reads for standard PIDs. The built-in fallback decoders cover engine RPM (01 0C), vehicle speed (01 0D) and coolant temperature (01 05).

This adapter is not a raw CAN interface, J2534 driver, OEM-enhanced diagnostic transport or ECU programming tool. USB VID/PID or a product string containing ELM327 does not prove authenticity or clone compatibility. The adapter is software-implemented but has not yet been tested against a physical ELM327 unit or vehicle.

## Optional OBDb signal pack

The OBDb SAE J1979 pack contains 205 standard request definitions and 1,095 signal definitions. The `oae-obdb` crate can load this data at runtime from a file path; it is deliberately not embedded in the application binary by default.

Set:

```sh
OAE_OBDB_SAEJ1979_PATH=/path/to/default.json
```

The live PID API then adds decoded OBDb signals to the response. Without this environment variable, the three built-in PID decoders remain available.

## Licensing notice

OBDb is licensed CC BY-SA 4.0. The upstream project asks products shipping OBDb data to contact `obdb@clutch.engineering` and join its Pelican Discord before launch. OAE has not contacted the upstream maintainers. Before shipping a product containing this pack, the project owner must review the ShareAlike/attribution obligations and make the requested contact. The source pack and its notice are preserved separately under `data/automotive/obdb`.
