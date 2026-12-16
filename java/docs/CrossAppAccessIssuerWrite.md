

# CrossAppAccessIssuerWrite

Fields of POST /admin/cross-app-access/trusted-issuers (issuer is required there) and PATCH /admin/cross-app-access/trusted-issuers/{issuerId} (only the fields that are sent change). An unknown field is refused.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**issuer** | **String** | https issuer URL, as in the iss claim. Unique in the organization. |  [optional] |
|**jwksUri** | **String** | https address of the provider&#39;s public keys, publicly reachable. |  [optional] |
|**allowedClientId** | **String** | client_id of a confidential client of the organization. |  [optional] |
|**allowedRedeemingClientIds** | **List&lt;String&gt;** |  |  [optional] |
|**enabled** | **Boolean** |  |  [optional] |



