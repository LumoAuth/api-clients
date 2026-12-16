# CheckAbacRequest

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**resourceType** | **String** |  | 
**action** | **String** |  | 
**resourceId** | **String** |  | [optional] 
**userId** | **UUID** | Ask about this user instead of the caller. Needs the &#x60;authz:check&#x60; scope (or the &#x60;authz.check&#x60; permission). Required with an API key. | [optional] 
**environment** | **[String: AnyCodable]** | Values of defined environment attributes. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


