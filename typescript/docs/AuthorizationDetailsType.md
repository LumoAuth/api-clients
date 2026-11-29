# AuthorizationDetailsType

An RFC 9396 authorization details type that the organization\'s applications may request in a user sign-in.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **number** |  | [default to undefined]
**type** | **string** | The identifier that a request names in authorization_details[].type. Cannot change. | [default to undefined]
**name** | **string** | Shown on the consent page. | [default to undefined]
**description** | **string** | Shown on the consent page under the name. | [default to undefined]
**allowedFields** | **Array&lt;string&gt;** | The common fields that a request of this type may carry; null &#x3D; all of them. | [default to undefined]
**allowedActions** | **Array&lt;string&gt;** | The values that actions may hold; null &#x3D; any value. | [default to undefined]
**createdAt** | **string** |  | [default to undefined]
**updatedAt** | **string** |  | [default to undefined]

## Example

```typescript
import { AuthorizationDetailsType } from '@lumoauth/api-client';

const instance: AuthorizationDetailsType = {
    id,
    type,
    name,
    description,
    allowedFields,
    allowedActions,
    createdAt,
    updatedAt,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
