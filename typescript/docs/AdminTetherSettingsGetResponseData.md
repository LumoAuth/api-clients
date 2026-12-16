# AdminTetherSettingsGetResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**require_device_approval** | **boolean** |  | [optional] [default to undefined]
**retention_days** | **number** | The organization\&#39;s own period. null: as long as the plan keeps records. | [optional] [default to undefined]
**effective_retention_days** | **number** | The period in force: the shorter of the own period and the plan\&#39;s. null: no limit. | [optional] [default to undefined]

## Example

```typescript
import { AdminTetherSettingsGetResponseData } from '@lumoauth/api-client';

const instance: AdminTetherSettingsGetResponseData = {
    require_device_approval,
    retention_days,
    effective_retention_days,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
