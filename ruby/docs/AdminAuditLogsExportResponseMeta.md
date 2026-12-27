# LumoAuthApiClient::AdminAuditLogsExportResponseMeta

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **total** | **Integer** |  | [optional] |
| **truncated** | **Boolean** | True when older entries match too and are not in the export. | [optional] |
| **exported_at** | **Time** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAuditLogsExportResponseMeta.new(
  total: null,
  truncated: null,
  exported_at: null
)
```

