# CheckAbacRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**resourceType** | **string** |  | [default to undefined]
**action** | **string** |  | [default to undefined]
**resourceId** | **string** |  | [optional] [default to undefined]
**userId** | **string** | Ask about this user instead of the caller. Needs the &#x60;authz:check&#x60; scope (or the &#x60;authz.check&#x60; permission). Required with an API key. | [optional] [default to undefined]
**environment** | **{ [key: string]: any; }** | Values of defined environment attributes. | [optional] [default to undefined]

## Example

```typescript
import { CheckAbacRequest } from '@lumoauth/api-client';

const instance: CheckAbacRequest = {
    resourceType,
    action,
    resourceId,
    userId,
    environment,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
