# AdminTetherSettingsGetResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**require_device_approval** | **boolean** |  | [optional] [default to undefined]
**retention_days** | **number** | The organization\&#39;s own period. null: as long as the plan keeps records. | [optional] [default to undefined]
**effective_retention_days** | **number** | The period in force: the shorter of the own period and the plan\&#39;s. null: no limit. | [optional] [default to undefined]
**mode** | **string** | What devices are served now. enforce: Deny and Ask rules block or hold actions. record: rules only record what they would have done. | [optional] [default to undefined]
**mode_reason** | **string** | Why the mode is record. plan: the plan has no rules that deny. seats: fewer device seats than enrolled devices, or none. trial: an administrator keeps all rules in monitor mode. null with enforce. | [optional] [default to undefined]
**device_seats** | **number** | Lumo Tether device seats that the organization holds. Rules deny while every enrolled device has a seat. | [optional] [default to undefined]
**devices** | **number** | Devices that hold a place now: active devices, and waiting ones while approval is required. | [optional] [default to undefined]
**device_allowance** | **number** | How many devices the organization may have. The larger of free_devices and device_seats; exactly device_seats while the mode is enforce for the plan. null: no limit. | [optional] [default to undefined]
**free_devices** | **number** | Devices that every plan records at no charge. | [optional] [default to undefined]

## Example

```typescript
import { AdminTetherSettingsGetResponseData } from '@lumoauth/api-client';

const instance: AdminTetherSettingsGetResponseData = {
    require_device_approval,
    retention_days,
    effective_retention_days,
    mode,
    mode_reason,
    device_seats,
    devices,
    device_allowance,
    free_devices,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
