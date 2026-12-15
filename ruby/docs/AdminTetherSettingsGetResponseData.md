# LumoAuthApiClient::AdminTetherSettingsGetResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **require_device_approval** | **Boolean** |  | [optional] |
| **retention_days** | **Integer** | The organization&#39;s own period. null: as long as the plan keeps records. | [optional] |
| **effective_retention_days** | **Integer** | The period in force: the shorter of the own period and the plan&#39;s. null: no limit. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminTetherSettingsGetResponseData.new(
  require_device_approval: null,
  retention_days: null,
  effective_retention_days: null
)
```

