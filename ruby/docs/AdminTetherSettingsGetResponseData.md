# LumoAuthApiClient::AdminTetherSettingsGetResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **require_device_approval** | **Boolean** |  | [optional] |
| **retention_days** | **Integer** | The organization&#39;s own period. null: as long as the plan keeps records. | [optional] |
| **effective_retention_days** | **Integer** | The period in force: the shorter of the own period and the plan&#39;s. null: no limit. | [optional] |
| **mode** | **String** | What devices are served now. enforce: Deny and Ask rules block or hold actions. record: rules only record what they would have done. | [optional] |
| **mode_reason** | **String** | Why the mode is record. plan: the plan has no rules that deny. seats: fewer device seats than enrolled devices, or none. trial: an administrator keeps all rules in monitor mode. null with enforce. | [optional] |
| **device_seats** | **Integer** | Lumo Tether device seats that the organization holds. Rules deny while every enrolled device has a seat. | [optional] |
| **devices** | **Integer** | Devices that hold a place now: active devices, and waiting ones while approval is required. | [optional] |
| **device_allowance** | **Integer** | How many devices the organization may have. The larger of free_devices and device_seats; exactly device_seats while the mode is enforce for the plan. null: no limit. | [optional] |
| **free_devices** | **Integer** | Devices that every plan records at no charge. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminTetherSettingsGetResponseData.new(
  require_device_approval: null,
  retention_days: null,
  effective_retention_days: null,
  mode: null,
  mode_reason: null,
  device_seats: null,
  devices: null,
  device_allowance: null,
  free_devices: null
)
```

