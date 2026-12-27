# SetUserAttributeResponseData

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**userId** | **UUID** |  | [optional] 
**attributeSlug** | **String** |  | [optional] 
**value** | **AnyCodable** | The stored value (any JSON type) | [optional] 
**defined** | **Bool** | Whether a user attribute with this slug is defined. When false, the value is stored as a trait that policies read only as &#x60;user.trait_&lt;slug&gt;&#x60;. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


