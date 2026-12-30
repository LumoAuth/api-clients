# LumoAuth.ApiClient.Model.AdminMcpLocalServersReadyRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ResourceUri** | **string** | A loopback address: localhost, 127.0.0.1 or [::1]. | 
**Name** | **string** | Name of a new server. Ignored when the address is registered already. | [optional] 
**ToolPolicyPresets** | **List&lt;AdminMcpLocalServersReadyRequest.ToolPolicyPresetsEnum&gt;** | Rules of a new server. Without it, tools that only read are open to everyone who can sign in. Ignored when the address is registered already. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

