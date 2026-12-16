

# AuthorizationServerMetadata


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**issuer** | **URI** |  |  |
|**authorizationEndpoint** | **URI** |  |  |
|**tokenEndpoint** | **URI** |  |  |
|**responseTypesSupported** | **List&lt;String&gt;** |  |  |
|**jwksUri** | **URI** |  |  |
|**registrationEndpoint** | **URI** |  |  [optional] |
|**scopesSupported** | **List&lt;String&gt;** | Standard OIDC scopes plus the organization&#39;s MCP scope vocabulary. |  [optional] |
|**responseModesSupported** | **List&lt;String&gt;** |  |  [optional] |
|**authorizationSigningAlgValuesSupported** | **List&lt;String&gt;** | JARM signing algorithms. |  [optional] |
|**grantTypesSupported** | **List&lt;String&gt;** |  |  [optional] |
|**tokenEndpointAuthMethodsSupported** | **List&lt;String&gt;** |  |  [optional] |
|**tokenEndpointAuthSigningAlgValuesSupported** | **List&lt;String&gt;** |  |  [optional] |
|**serviceDocumentation** | **URI** |  |  [optional] |
|**uiLocalesSupported** | **List&lt;String&gt;** |  |  [optional] |
|**revocationEndpoint** | **URI** |  |  [optional] |
|**revocationEndpointAuthMethodsSupported** | **List&lt;String&gt;** |  |  [optional] |
|**introspectionEndpoint** | **URI** |  |  [optional] |
|**introspectionEndpointAuthMethodsSupported** | **List&lt;String&gt;** |  |  [optional] |
|**codeChallengeMethodsSupported** | **List&lt;String&gt;** |  |  [optional] |
|**authorizationResponseIssParameterSupported** | **Boolean** |  |  [optional] |
|**requestParameterSupported** | **Boolean** |  |  [optional] |
|**requestUriParameterSupported** | **Boolean** |  |  [optional] |
|**requireRequestUriRegistration** | **Boolean** |  |  [optional] |
|**requireSignedRequestObject** | **Boolean** |  |  [optional] |
|**requestObjectSigningAlgValuesSupported** | **List&lt;String&gt;** |  |  [optional] |
|**deviceAuthorizationEndpoint** | **URI** |  |  [optional] |
|**pushedAuthorizationRequestEndpoint** | **URI** |  |  [optional] |
|**requirePushedAuthorizationRequests** | **Boolean** |  |  [optional] |
|**dpopSigningAlgValuesSupported** | **List&lt;String&gt;** |  |  [optional] |
|**backchannelAuthenticationEndpoint** | **URI** |  |  [optional] |
|**backchannelTokenDeliveryModesSupported** | **List&lt;String&gt;** |  |  [optional] |
|**backchannelUserCodeParameterSupported** | **Boolean** |  |  [optional] |
|**resourceIndicatorsSupported** | **Boolean** |  |  [optional] |
|**entityProfilesSupported** | **List&lt;String&gt;** |  |  [optional] |
|**clientIdMetadataDocumentSupported** | **Boolean** | Present (true) unless the organization switched Client ID Metadata Documents off. |  [optional] |
|**protectedResources** | **List&lt;URI&gt;** | Personal Agent Protocol: https://{domain} for each of the organization&#39;s Company domains, then the other resources that it offers personal agents. Only while the protocol is switched on, and only in the document of the issuer that the organization chose as its Company identifier. |  [optional] |
|**authorizationGrantProfilesSupported** | **List&lt;String&gt;** | Only when the organization accepts ID-JAGs (urn:ietf:params:oauth:grant-profile:id-jag) or Workload Authorization Grants (urn:ietf:params:oauth:grant-profile:wag). |  [optional] |
|**authorizationDetailsTypesSupported** | **List&lt;String&gt;** | RFC 9396 §10: the organization&#39;s authorization details types, which its applications may request with authorization_details in a user sign-in. Only when the organization defined at least one. |  [optional] |
|**opPolicyUri** | **URI** | The Privacy policy URL of the organization&#39;s login page settings. Only when it is set. |  [optional] |
|**opTosUri** | **URI** | The Terms of service URL of the organization&#39;s login page settings. Only when it is set. |  [optional] |



