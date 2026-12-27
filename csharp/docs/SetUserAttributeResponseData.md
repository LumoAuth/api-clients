# LumoAuth.ApiClient.Model.SetUserAttributeResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**UserId** | **Guid** |  | [optional] 
**AttributeSlug** | **string** |  | [optional] 
**Value** | **Object** | The stored value (any JSON type) | [optional] 
**Defined** | **bool** | Whether a user attribute with this slug is defined. When false, the value is stored as a trait that policies read only as &#x60;user.trait_&lt;slug&gt;&#x60;. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

