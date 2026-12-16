

# CrossAppAccessIssuer

An external identity provider whose identity assertions the organization accepts.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **Integer** |  |  |
|**issuer** | **String** |  |  |
|**jwksUri** | **String** | null &#x3D; found through the issuer&#39;s metadata. |  |
|**allowedClientId** | **String** | Only assertions that name this client_id are accepted. |  |
|**allowedRedeemingClientIds** | **List&lt;String&gt;** | The clients that may redeem; [] &#x3D; every client with redemption on. |  |
|**subjectMappingStrategy** | **String** | How the person of an assertion is found: email &#x3D; by verified email address. |  [readonly] |
|**enabled** | **Boolean** |  |  |
|**createdAt** | **OffsetDateTime** |  |  |



