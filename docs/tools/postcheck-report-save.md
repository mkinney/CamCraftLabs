# Recover from a comparison report save failure

Run the standalone comparison after collecting checker and external interpreter evidence:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/canon out/postcheck
```

The comparator saves `out/postcheck/compare.json` before printing summaries. If it cannot
save, it returns status 2 and names the destination with a space/permission recovery hint.
Check free space, directory permissions and whether a directory occupies `compare.json`,
then rerun the same comparison with the original evidence. An earlier report is retained
until the complete replacement is ready; it describes the earlier run, not the failed retry.

The temporary report is written in the destination directory and replaced atomically.
Handled failures remove the temporary file. An interrupted process can leave a `.compare-*`
file; it is not a comparison result. Atomic replacement does not promise power-loss
durability, serialize concurrent writers or authenticate the evidence. Completed differences
remain non-blocking; missing evidence retains status 2 and its diagnostic report.
