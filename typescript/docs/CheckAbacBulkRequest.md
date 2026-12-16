# CheckAbacBulkRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**checks** | **Array&lt;{ [key: string]: any; }&gt;** | Each {\&quot;resourceType\&quot;, \&quot;action\&quot;, \&quot;resourceId\&quot;}. | [default to undefined]
**userId** | **string** | Ask about this user instead of the caller, for every check. Needs the &#x60;authz:check&#x60; scope (or the &#x60;authz.check&#x60; permission). Required with an API key. | [optional] [default to undefined]
**environment** | **{ [key: string]: any; }** |  | [optional] [default to undefined]

## Example

```typescript
import { CheckAbacBulkRequest } from '@lumoauth/api-client';

const instance: CheckAbacBulkRequest = {
    checks,
    userId,
    environment,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
