# # CheckAbacBulkRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**checks** | **array<string,mixed>[]** | Each {\&quot;resourceType\&quot;, \&quot;action\&quot;, \&quot;resourceId\&quot;}. |
**userId** | **string** | Ask about this user instead of the caller, for every check. Needs the &#x60;authz:check&#x60; scope (or the &#x60;authz.check&#x60; permission). Required with an API key. | [optional]
**environment** | **array<string,mixed>** |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
