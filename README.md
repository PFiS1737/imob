# imob

CLI and library for image obfuscation using the Gilbert Curve.

## CLI usage

```text
CLI for image obfuscation using Gilbert Curve

Usage: imob [OPTIONS] <MODE> <INPUT>

Arguments:
  <MODE>
          Transform mode

          Possible values:
          - encrypt: Encrypt the image
          - decrypt: Decrypt the image

  <INPUT>
          Input image path or URL

Options:
  -o, --output <OUTPUT>
          Output image path (respect the extension)

          [default: output.png]

      --offset <OFFSET>
          Specify the absolute pixel offset

      --ratio <RATIO>
          Specify the offset ratio of total pixels (0 to 1)

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```

## References

- [jakubcerveny/gilbert](https://github.com/jakubcerveny/gilbert)
