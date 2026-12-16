# CheckAbacBulkRequest

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**checks** | [[String: AnyCodable]] | Each {\&quot;resourceType\&quot;, \&quot;action\&quot;, \&quot;resourceId\&quot;}. | 
**userId** | **UUID** | Ask about this user instead of the caller, for every check. Needs the &#x60;authz:check&#x60; scope (or the &#x60;authz.check&#x60; permission). Required with an API key. | [optional] 
**environment** | **[String: AnyCodable]** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


