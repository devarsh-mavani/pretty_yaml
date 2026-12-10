# `goTemplate`

Control whether Go template actions (`{{ ... }}`) are recognized, as used by Helm charts and helmfile values files.

When enabled, YAML around the template actions is formatted as usual, while the actions themselves are kept as-is:

- Lines made only of control actions, like `{{- if ... }}`, `{{ else }}`, `{{ range ... }}`, `{{ end }}`, `{{/* ... */}}` and `{{ $x := ... }}`, are treated like comments, so they're indented like the YAML node that follows them.
- Other actions, like `{{ .Values.x | quote }}`, can be used as scalars or inside scalars, including inside double-quoted scalars.

Templates that generate YAML structure by themselves can't be checked as YAML, for example `{{ include "x" . }}` placed where a key is expected. Such files will fail to parse and are left unchanged.

When used as dprint plugin, this is always enabled for files with the `.gotmpl` extension, like `values.yaml.gotmpl`. Add them to the `associations` of the plugin to format them.

Default option is `false`.

## Example

```yaml
spec:
  {{- if .Values.replicas }}
  replicas: {{ .Values.replicas }}
  {{- end }}
  containers:
  {{- range .Values.containers }}
  - name: {{ .name | quote }}
    image: "{{ .repo }}:{{ .tag }}"
  {{- end }}
```
