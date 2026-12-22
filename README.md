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
  -b, --backend <BACKEND>
          Backend to use for the transformation

          Possible values:
          - gilbert: Gilbert curve transformation
          - shuffle: Shuffle transformation

          [default: gilbert]

  -o, --output <OUTPUT>
          Output image path (respect the extension)

          [default: output.png]

      --offset <OFFSET>
          Specify the absolute pixel offset

      --ratio <RATIO>
          Specify the offset ratio of total pixels (0 to 1)

      --password <PASSWORD>
          Password used to generate the block permutation

      --block-size <BLOCK_SIZE>
          Size of each square block in pixels

          [default: 8]

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```

## References

- [jakubcerveny/gilbert](https://github.com/jakubcerveny/gilbert)
