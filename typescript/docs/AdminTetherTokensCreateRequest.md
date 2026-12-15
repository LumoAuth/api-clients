# AdminTetherTokensCreateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **string** |  | [default to undefined]
**expires_in_days** | **number** |  | [optional] [default to 30]
**max_uses** | **number** | How many computers can enroll with it. null: no limit. | [optional] [default to undefined]

## Example

```typescript
import { AdminTetherTokensCreateRequest } from '@lumoauth/api-client';

const instance: AdminTetherTokensCreateRequest = {
    name,
    expires_in_days,
    max_uses,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
