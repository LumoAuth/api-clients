# AdminMcpLocalServersReadyRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**resource_uri** | **String** | A loopback address: localhost, 127.0.0.1 or [::1]. | 
**name** | Option<**String**> | Name of a new server. Ignored when the address is registered already. | [optional]
**tool_policy_presets** | Option<**Vec<String>**> | Rules of a new server. Without it, tools that only read are open to everyone who can sign in. Ignored when the address is registered already. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


