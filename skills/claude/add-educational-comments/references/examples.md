# Examples

Load when: showing the missing-file reply or a custom-configuration invocation.

## Examples

### Missing File

```text
[user]
> /add-educational-comments
[agent]
> Please provide a file or files to add educational comments to. Preferably as chat variable or attached context.
```

### Custom Configuration

```text
[user]
> /add-educational-comments #file:output_name.py Comment Detail = 1, Repetitiveness = 1, Line Number = no
```

Interpret `Line Number = no` as `Line Number Referencing = no` and adjust behavior accordingly while maintaining all rules above.
