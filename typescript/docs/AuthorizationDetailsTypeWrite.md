# AuthorizationDetailsTypeWrite

Fields of POST /admin/authorization-details-types (type and name are required there) and PATCH /admin/authorization-details-types/{typeId} (only the fields that are sent change; type cannot change).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **string** | 1 to 128 characters of a name or URI: letters, digits and URI characters, starting with a letter or digit, no spaces. Unique in the organization. | [optional] [default to undefined]
**name** | **string** |  | [optional] [default to undefined]
**description** | **string** |  | [optional] [default to undefined]
**allowedFields** | **Array&lt;string&gt;** | null (the default) &#x3D; every common field. | [optional] [default to undefined]
**allowedActions** | **Array&lt;string&gt;** | null (the default) &#x3D; any action. | [optional] [default to undefined]

## Example

```typescript
import { AuthorizationDetailsTypeWrite } from '@lumoauth/api-client';

const instance: AuthorizationDetailsTypeWrite = {
    type,
    name,
    description,
    allowedFields,
    allowedActions,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
