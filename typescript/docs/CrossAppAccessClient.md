# CrossAppAccessClient

The Cross App Access flags of an OAuth client.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **number** |  | [default to undefined]
**clientId** | **string** |  | [default to undefined]
**name** | **string** |  | [default to undefined]
**crossAppAccessEnabled** | **boolean** | The client may obtain identity assertions (it also needs a grant policy). | [default to undefined]
**idJagRedemptionEnabled** | **boolean** | The client may redeem identity assertions of trusted issuers. | [default to undefined]

## Example

```typescript
import { CrossAppAccessClient } from '@lumoauth/api-client';

const instance: CrossAppAccessClient = {
    id,
    clientId,
    name,
    crossAppAccessEnabled,
    idJagRedemptionEnabled,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
