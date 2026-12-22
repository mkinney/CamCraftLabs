# Repeated translation languages

The docs translation CLI processes each distinct `--lang` value once, in the
order of its first occurrence. This applies to `status`, `plan`, `apply`, `build`
and `check`. Language spelling and case remain significant.

For example, when assembling options from several language lists:

```sh
python3 -I tools/docs-i18n/docs_i18n.py plan \
  --repo /path/to/checkout --ref HEAD --path docs/user-guide \
  --lang de --lang fr --lang de --memory /tmp/docs-memory \
  --jobs /tmp/docs-jobs
```

This plans German followed by French. The second `--lang de` does not try to
write the German jobs again. Existing jobs from an earlier invocation still
require a new `--jobs` folder; they are never overwritten by this change.

If an older version stopped with “has job files already” after receiving a
repeated language, keep those jobs and use a fresh jobs folder for the retry.
Removing duplicate options also lets that older version complete normally.

This change adds no translation or native review. Broader pipeline rollout and
native review remain tracked by #768.
