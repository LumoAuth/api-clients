# SetUserAttributeResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**userId** | **string** |  | [optional] [default to undefined]
**attributeSlug** | **string** |  | [optional] [default to undefined]
**value** | **any** | The stored value (any JSON type) | [optional] [default to undefined]
**defined** | **boolean** | Whether a user attribute with this slug is defined. When false, the value is stored as a trait that policies read only as &#x60;user.trait_&lt;slug&gt;&#x60;. | [optional] [default to undefined]

## Example

```typescript
import { SetUserAttributeResponseData } from '@lumoauth/api-client';

const instance: SetUserAttributeResponseData = {
    userId,
    attributeSlug,
    value,
    defined,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
