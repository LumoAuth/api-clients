# ActionRecordKeysResponseKeysItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**kty** | **string** |  | [default to undefined]
**kid** | **string** |  | [default to undefined]
**use** | **string** |  | [optional] [default to undefined]
**alg** | **string** |  | [default to undefined]
**lumo_key_status** | **string** | active: signs now. rotated: replaced, still trusted for the records it signed. revoked: an administrator revoked it; treat its records with care. removed: the signing key was deleted. | [optional] [default to undefined]

## Example

```typescript
import { ActionRecordKeysResponseKeysItem } from '@lumoauth/api-client';

const instance: ActionRecordKeysResponseKeysItem = {
    kty,
    kid,
    use,
    alg,
    lumo_key_status,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
