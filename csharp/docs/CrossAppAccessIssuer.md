# LumoAuth.ApiClient.Model.CrossAppAccessIssuer
An external identity provider whose identity assertions the organization accepts.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **int** |  | 
**Issuer** | **string** |  | 
**JwksUri** | **string** | null &#x3D; found through the issuer&#39;s metadata. | 
**AllowedClientId** | **string** | Only assertions that name this client_id are accepted. | 
**AllowedRedeemingClientIds** | **List&lt;string&gt;** | The clients that may redeem; [] &#x3D; every client with redemption on. | 
**SubjectMappingStrategy** | **string** | How the person of an assertion is found: email &#x3D; by verified email address. | [readonly] 
**Enabled** | **bool** |  | 
**CreatedAt** | **DateTime** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

