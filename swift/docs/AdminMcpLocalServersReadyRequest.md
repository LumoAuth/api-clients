# AdminMcpLocalServersReadyRequest

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**resourceUri** | **String** | A loopback address: localhost, 127.0.0.1 or [::1]. | 
**name** | **String** | Name of a new server. Ignored when the address is registered already. | [optional] 
**toolPolicyPresets** | **[String]** | Rules of a new server. Without it, tools that only read are open to everyone who can sign in. Ignored when the address is registered already. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


