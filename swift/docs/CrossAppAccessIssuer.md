# CrossAppAccessIssuer

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **Int** |  | 
**issuer** | **String** |  | 
**jwksUri** | **String** | null &#x3D; found through the issuer&#39;s metadata. | 
**allowedClientId** | **String** | Only assertions that name this client_id are accepted. | 
**allowedRedeemingClientIds** | **[String]** | The clients that may redeem; [] &#x3D; every client with redemption on. | 
**subjectMappingStrategy** | **String** | How the person of an assertion is found: email &#x3D; by verified email address. | [readonly] 
**enabled** | **Bool** |  | 
**createdAt** | **Date** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


